# Which parts of the wiring that follows a smell help by themselves?

As in `hand-wired-smell`, creatures are wired by hand, never mutate, and meet creatures that wander without smelling, in 40 shared worlds for 5,000 ticks. The full wiring has five connections: smell to the memory neuron, and from both smell and the memory to "move forward" and "turn left". Here creatures have only some of them (the number says how many), or have no memory and use adapting neurons for moving and turning. The two biases that set the wandering were chosen first for each design.

How often each design came out ahead, and its mean share:

| Design | Default world | Sparse world |
|---|---|---|
| nothing (control) | 26 of 40, 0.58 | 27 of 40, 0.59 |
| 1: smell to move | 27 of 40, 0.64 | 39 of 40, 0.94 |
| 1: smell to turn | 32 of 40, 0.68 | 31 of 40, 0.76 |
| 1: memory to move | 29 of 40, 0.64 | 34 of 40, 0.75 |
| 1: memory to turn | 37 of 40, 0.78 | 28 of 40, 0.64 |
| 2: smell to memory to move | 33 of 40, 0.74 | 37 of 40, 0.86 |
| 2: smell to memory to turn | 20 of 40, 0.51 | 13 of 40, 0.37 |
| 2: smell to move and turn | 35 of 40, 0.73 | 37 of 40, 0.90 |
| 3: compares, to move | 40 of 40, 0.88 | 36 of 40, 0.88 |
| 3: compares, to turn | 36 of 40, 0.77 | 37 of 40, 0.86 |
| 4: without smell to move | 38 of 40, 0.82 | 37 of 40, 0.90 |
| 4: without smell to turn | 33 of 40, 0.72 | 35 of 40, 0.83 |
| 4: without memory to move | 39 of 40, 0.89 | 40 of 40, 0.99 |
| 4: without memory to turn | 32 of 40, 0.71 | 39 of 40, 0.87 |
| 5: all | 33 of 40, 0.72 | 37 of 40, 0.88 |
| adapting at 1: smell to move | 28 of 40, 0.64 | 37 of 40, 0.85 |
| adapting at 1: smell to turn | 27 of 40, 0.65 | 37 of 40, 0.81 |
| adapting at 1: smell to move and turn | 37 of 40, 0.84 | 40 of 40, 0.97 |
| adapting at 0.5: smell to move | 35 of 40, 0.75 | 39 of 40, 0.92 |
| adapting at 0.5: smell to turn | 39 of 40, 0.84 | 38 of 40, 0.91 |
| adapting at 0.5: smell to move and turn | 40 of 40, 0.93 | 40 of 40, 1.00 |
| adapting at 0.2: smell to move | 39 of 40, 0.87 | 40 of 40, 0.99 |
| adapting at 0.2: smell to turn | 39 of 40, 0.93 | 40 of 40, 0.98 |
| adapting at 0.2: smell to move and turn | 40 of 40, 0.98 | 40 of 40, 1.00 |
| adapting at 0.05: smell to move | 40 of 40, 0.87 | 40 of 40, 0.98 |
| adapting at 0.05: smell to turn | 38 of 40, 0.87 | 35 of 40, 0.79 |
| adapting at 0.05: smell to move and turn | 39 of 40, 0.94 | 34 of 40, 0.79 |

- **The connections don't only pay off together.** In the sparse world, one connection from smell to "move forward" is enough to win 39 of 40.
- **One connection to an adapting neuron works in both worlds,** at rates from 0.05 to 0.5: ahead in 35 to 40 of 40. It does at least as well as the full wiring with a memory.
- **Both connections with adapting at 0.2 do best:** 40 of 40 in both worlds.

**Limits:** small gains here aren't from smell. The memory neuron without smell is only a source of noise, yet it won 37 of 40 in the default world when connected to turning, probably by improving the wandering. So in the default world, the single connections to ordinary neurons (27 to 37 of 40) can't be told apart from better wandering. The control itself was ahead in 26 and 27. The opponents are simple, not evolved.
