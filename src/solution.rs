use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task, TaskKind};
use crate::engine::Pool;

/// `Io` jobs allowed to run while a `Cpu` job waits. Three of them (30 units)
/// leave room for two `Cpu` jobs (70 units).
const IO_LIMIT_WHILE_CPU_WAITS: usize = 3;
const IO_COST: usize = 10;
const CPU_COST: usize = 35;

/// `Cpu` jobs first, and `Io` jobs fill the gaps without taking the room kept
/// for two `Cpu` jobs. Jobs of the same kind are dispatched oldest first.
#[derive(Default)]
pub(crate) struct Solution {
    io: VecDeque<WaitingTask>,
    cpu: VecDeque<WaitingTask>,
}

/// How many `Io` jobs are running, worked out from what is free:
/// used = 10 * io + 35 * cpu, and running = io + cpu.
fn running_io(free: Capacity) -> usize {
    let running = NUM_WORKERS - free.slots;
    let used = (CPU_BUDGET - free.budget) as usize;
    let running_cpu = used.saturating_sub(IO_COST * running) / (CPU_COST - IO_COST);
    running.saturating_sub(running_cpu)
}

impl Policy for Solution {
    fn push(&mut self, job: WaitingTask) {
        match job.task.kind {
            TaskKind::Io => self.io.push_back(job),
            TaskKind::Cpu => self.cpu.push_back(job),
        }
    }

    fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {
        if self.cpu.front().is_some_and(|job| free.fits(job)) {
            return self.cpu.pop_front();
        }
        if !self.cpu.is_empty() && running_io(free) >= IO_LIMIT_WHILE_CPU_WAITS {
            return None; // keep the remaining room for a `Cpu` job
        }
        if self.io.front().is_some_and(|job| free.fits(job)) {
            return self.io.pop_front();
        }
        None
    }

    fn len(&self) -> usize {
        self.io.len() + self.cpu.len()
    }
}

impl Solution {
    /// Reserve a worker slot and the job's budget as soon as it is dispatched.
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.dispatched += 1;
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.peak_workers = c.peak_workers.max(c.workers_reserved);
        c.peak_cpu = c.peak_cpu.max(c.cpu_reserved);
    }

    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: CPU_BUDGET - c.cpu_reserved,
        }
    }

    /// Stop only when no job is waiting and the producer is done.
    pub(crate) fn should_stop(_c: &Counters, queue_empty: bool, arrivals_closed: bool) -> bool {
        queue_empty && arrivals_closed
    }

    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();
        loop {
            // The receiver lock is released at the end of this statement.
            let message = rx.lock().expect("receiver mutex poisoned").recv();
            let Ok(x) = message else { break };
            let t = x.task;
            let a = p.start_task(w, &t);
            t.run();
            let b = p.finish_task(w, &t);
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a - p.origin(),
                finish: b - p.origin(),
            });
        }
        v
    }
}