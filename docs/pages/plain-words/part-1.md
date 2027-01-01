# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### control

**In plain words:** Gives tools to choose a first step and judge whether a later step is accurate enough. Use them when building a simulation loop that must keep errors within your chosen limits.

### cash_karp

**In plain words:** Gives a recipe for following change that estimates error without reusing the last calculation in the next step. Use it when comparing ways to follow a decay curve with steps that adjust to your accuracy needs.

### dense

**In plain words:** Gives values between the steps of a calculation and totals over the path. Use this group to make a chart at chosen times or add up how much flowed during a run.

### dop853

**In plain words:** Gives tools to follow smooth changes with high accuracy, sample the path and stop at a chosen crossing. Use this group when a simulation needs many correct digits, including between its steps.

### dopri5

**In plain words:** Gives a recipe for following change that carries the last calculation of an accepted step into the next step. Use it to follow a moving system while letting the solver adjust the steps to your accuracy needs.

### event

**In plain words:** Finds when a value crosses a chosen level while following a changing system. Use this group to stop a simulation when a ball reaches the floor, or to select only crossings in a chosen direction.

### fixed

**In plain words:** Gives ways to follow change with evenly spaced steps, including a way to estimate error by repeating the calculation with smaller steps. Use this group when a simulation must use a step count you choose.

### linalg

**In plain words:** Finds unknown values in linked equations and provides tools to reuse the work for further answers. Use this group when several quantities in a model must satisfy their equations together.

### rkf45

**In plain words:** Gives a recipe for following change whose final sample comes from the middle of the step. Use it as another way to follow a decay curve while adjusting step sizes from an error estimate.

### tableau

**In plain words:** Gives a recipe that combines samples of change to advance a calculation and estimate its error. Use it when choosing how a simulation takes each step; it can reuse the last sample in the next step.

### fixed_tableaus

**In plain words:** Gives a choice of recipes for taking steps without estimating their error. Use this group to compare ways of following motion when your simulation already has a fixed schedule of steps.

### band_lu

**In plain words:** Finds unknown values in linked equations whose table of numbers has nonzero entries only near its diagonal. Use this group when each quantity in a model is linked only to nearby quantities, so storing the whole table would waste space.

### event_dir

**In plain words:** Finds a crossing only when it goes in the direction you choose as the simulation runs. Use it to catch a ball passing a chosen height on the way down while ignoring its upward crossing.

### lu_extras

**In plain words:** Gives more answers from equations you have already prepared to solve, including answers with the rows and columns exchanged. Use this group when a model needs that changed arrangement without repeating the preparation.

### lu_rcond

**In plain words:** Estimates how strongly small errors in the numbers of linked equations can affect the answer. Use this group when checking whether a model's result may be sensitive to small changes in its data.

### fixed_richardson

**In plain words:** Gives a corrected result and an error estimate by combining runs with evenly spaced steps and smaller steps. Use it when a simulation has a fixed step count but you also want to judge its accuracy.
