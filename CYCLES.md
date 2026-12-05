### Step 0, Perplexity:

Going into the repo for the first time, I read the README file and went the CLIENT file before finishing and was overwhelmed. After skimming though it I continued the README file and noticed the manager works like queue (FIFO). There are some complains likely problems with implementation that are more than likely going to require improving later. The last bit of information talks stuff about the jobs. The final thing is just commands of how to run tests and compare solutions. I remember seeing ‘cargo test’ during lecture but not understanding it entirely. After a quick search, it compiles and runs documentation tests among others things that I believe are not the focus of the assignment. Also, one important note is that I don’t really use GitHub so I don’t know much git commands either. Other than that, nothing much more to say but to go on ahead and get onto the next step.

### Step 1, Comprehension:

This time around, I carefully looked into the CLIENT.md and I believe the objective is provide the dispatch policy that decides which pending job should run next. Every job requires one worker and part of a shared budget. The task manager is in charge of sending the fit job decided by the policy to a worker. The manager also keeps the pending jobs in the dispatch policy.

For every run, there are 1000 jobs of types: Io and Cpu. The first type make up about 70% and 10 units. The second make up 30% and cost 35 units. With 8 workers, the dispatch policy should be able to choose the right job for the next available worker on a budget of 100 units. It is important to note that here the budget units are a scheduling limit not a measurement of CPU usuage.

It took me a while to understand the Baseline implementation but if I understood it correctly, that implementation waits until there is enough budget units to dispatch the oldest waiting job, the same that first arrived before others that has not been popped yet. For example, say I already have seven workers currently working on a task. One worker is left to be able to receive a stored job in the dispatch policy. However, with this implementation, because the job costs 20 units for example and there is only 10 free budget units, the worker can not take this job until another worker has finished its job, returning the units it used to complete the job. One can see the limitations of this doing it this way which leaves the problem of how it can be improved. This I believe, is the goal.
### Step 2, Engagement:

### Step 3, Discourse:

### Step 4, Reflections: