### Step 0, Perplexity:

Going into the repo for the first time, I read the README file and went to the CLIENT file before finishing and was overwhelmed. After skimming through it I continued the README file and noticed the manager works like queue (FIFO). There are some complaints, likely problems with implementation that are more than likely going to require improving later. The last bit of information talks about the jobs. The final thing is just commands of how to run tests and compare solutions. I remember seeing ‘cargo test’ during lecture but not understanding it entirely. After a quick search, it compiles and runs documentation tests among other things that I believe are not the focus of the assignment. Also, one important note is that I don’t really use GitHub so I don’t know much git commands either. Other than that, nothing much more to say but to go on ahead and get onto the next step.

### Step 1, Comprehension:

This time around, I carefully looked into the CLIENT.md and I believe the objective is to provide the dispatch policy that decides which pending job should run next. Every job requires one worker and part of a shared budget. The task manager is in charge of sending the the job that fits decided by the policy to a worker. The manager also keeps the pending jobs in the dispatch policy.

For every run, there are 1000 jobs of types: Io and Cpu. The first type make up about 70% and 10 units. The second make up 30% and cost 35 units. With 8 workers, the dispatch policy should be able to choose the right job for the next available worker on a budget of 100 units. It is important to note that here the budget units are a scheduling limit not a measurement of CPU usuage.

It took me a while to understand the Baseline implementation but if I understood it correctly, that implementation waits until there is enough budget units to dispatch the oldest waiting job, the same that first arrived before others that have not been popped yet. For example, say I already have seven workers currently working on a task each of type 1. One worker is left to be able to receive a stored job in the dispatch policy. However, with this implementation, because the job costs 35 units for example and there is only 30 free budget units, the worker can not take this job until another worker has finished its job, returning the units it used to complete the job. One can see the limitations of doing it this way which leaves the problem of how it can be improved. This I believe, is the goal.

The README also reports three complaints: it seems like only one worker is running, the budget goes over 100 when many jobs arrive, and jobs stop running after a quiet pause. These matter because CLIENT.md guarantees that workers run in parallel, reserved budget never exceeds 100, and the manager keeps running through quiet periods.
### Step 2, Engagement:
#### The Problem
To recap, the problem is that the Baseline implementation does not always send a job that could use an available worker. It can get stuck when there are not enough budget units to give the front task to the next available worker, even though pending jobs behind it may fit within the available budget.


#### The necessary change
Instead of pop returning None when this happens, it should return another job that fits in free. If this is done, however, a Cpu task may be continuously skipped over while Io tasks keep using the budget. An idea is that if, at the moment pop is called, there are enough units and an available worker to complete a Cpu task, then that task is sent to a worker by the manager. If not, the policy checks whether there is enough budget for an Io task.

#### Bug fixes
There are also three bugs in solution.rs. First, run_worker holds the receiver lock while a job runs, so the other workers must wait. I would release the lock after receiving the job and before running it. Second, budget is not reserved until a job starts, so the manager can dispatch jobs against the same free units. I would reserve the budget in on_dispatch instead of on_start. Third, should_stop can end the run during a quiet pause. I would stop only when no job is waiting and the producer is done.
#### Expectations

If the policy is changed as proposed and applied to the previous example, the one available worker could take an Io task, using 10 of the 30 available units. This gets another task running from the larger share of the workload instead of leaving the worker idle. Because each run has 1,000 jobs, the approximate total budget costs for Io and Cpu tasks are 7,000 and 10,500 units respectively. Even though Io tasks cost less overall, stalling them would hurt in the long run since they make up 70% of the workload.
#### Downsides?
If Cpu jobs keep arriving, an older Io job could be passed over repeatedly because Cpu jobs have priority. It may only run when there is leftover room that a Cpu job can't use. To limit this, if an Io job has been waiting more than 1 second, it is sent before any Cpu job. If it doesn't fit yet, nothing else is sent until it does. The tradeoff is that some budget or workers may briefly sit idle.
#### Testing
1. Cpu priority: add an Io job followed by a Cpu job, with 100 units free and neither waiting more than 1 second. pop should return the Cpu job.

2. Filling gaps: use the same jobs with only 30 units free. pop should return the Io job.

3. Waiting limit: call pop after the Io job has waited more than 1 second, with 100 units free. It should return the Io job first.

4. No free workers: with zero free worker slots, pop should return None.

I would then run cargo test --all-targets and the comparison against Baseline several times, since each workload is random. I would compare total completion time, average wait, and the longest wait for each job type, while checking that the budget never exceeds 100 and all 1,000 jobs finish. To check the bug fixes, I would confirm that several jobs run at the same time, that many Cpu jobs arriving at once never push the budget over 100, and that a job arriving after a long pause still finishes.

#### Results:
Attempt 1:

After running: ```cargo test --all-targets```

test result: ok. 25 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.63s

After running : ```cargo run --release```

Completed 1000 tasks in 45.27 s
Average wait: 6351.82 ms; average turnaround: 6549.30 ms
Peak reserved slots: 8/8; peak budget: 100/100
Final reserved slots: 0; final budget: 0
all 1000 jobs done, budget ok :)
Saved 1000 task records and 425 monitor samples to runs/1796517823393-27120

After running: ```cargo test --release compare_solution_with_baseline -- --ignored --nocapture```

Baseline records: runs/1796517972218-1668 | Solution records: runs/1796518020363-1668
Same 1000 jobs | baseline 40.964 s | solution 48.139 s | time saved -17.51%
test tests::compare_solution_with_baseline ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 25 filtered out; finished in 89.12s

It seems that all tests passed which I'm assuming is a good thing and in the 1000 task run it did not use more than 8 workers nor more than 100 budget units, suggesting the implementation fixed the budget bug. However for this run, my implementation was 17.51% slower than the Basline. I'm not sure what the reason could be.

Attempt 2:

My first policy was slower than Baseline, so I changed it. Cpu jobs still go first when they fit, but while a Cpu job is waiting, at most three Io jobs can run. This keeps room for two Cpu jobs, since three Io jobs use 30 units and two Cpu jobs use 70. I also removed the 1-second waiting rule.

After running: ```cargo test --all-targets```

test result: ok. 24 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.75s

After running : ```cargo run --release```

Completed 1000 tasks in 38.77 s
Average wait: 10086.02 ms; average turnaround: 10296.66 ms
Peak reserved slots: 8/8; peak budget: 100/100
Final reserved slots: 0; final budget: 0
all 1000 jobs done, budget ok :)
Saved 1000 task records and 358 monitor samples to runs/1796523384581-27636

After running: ```cargo test --release compare_solution_with_baseline -- --ignored --nocapture```

Baseline records: runs/1796523497494-28068 | Solution records: runs/1796523534990-28068
Same 1000 jobs | baseline 39.661 s | solution 37.491 s | time saved +5.47%
test tests::compare_solution_with_baseline ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 24 filtered out; finished in 77.16s

These results seem to suggest reservin room for two Cpu tasks actually helped prevent them from piling up near the end. However, the average wait time did go up by a few seconds. This could a tradeoff of optimizing the completion time and reducing job wait time. I think I will stick with this implementation for now but I believe there could be other areas of improvement.
### Step 3, Discourse:

### Step 4, Reflections: