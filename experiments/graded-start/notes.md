# Do graded populations still die out more often early on, if they start with half the spread of weights and biases?

**Not clearly, by the limit set beforehand, so on/off neurons were removed. In the default world it was close, and graded populations probably still die out somewhat more.**

The test is that of `graded-extinction` with new seeds: 400 random populations of each kind ran for 5,000 ticks in each world, without learning. The starting weights and biases of graded creatures had a standard deviation of 0.5 instead of 1. On/off creatures started with 1, as before.

| World | Graded, died out | On/off, died out | Difference (standard error) |
|---|---|---|---|
| Default | 162 of 400 | 126 of 400 | 9.0 percentage points (3.4) |
| Sparse | 4 of 400 | 0 of 400 | 1.0 percentage points (0.5) |

The limit was 3 standard errors. The difference in the default world is 2.7.

- **In the sparse world, the smaller spread nearly removed the problem.** With the full spread, 43 of 400 graded populations died out (`graded-extinction`).
- **In the default world, it made little difference.** With the full spread, 169 of 400 died out.
- **Graded creatures ate more at first, but still less than on/off ones.** On food, they tried to eat 9% of the time in the default world and 11% in the sparse one, over the first 100 ticks. With the full spread it was 6% and 7%. On/off creatures ate 15% and 17% of the time.

**Not tested:** how a smaller starting spread affects what creatures evolve into. The contests in `graded-outputs` and `graded-learning` were between populations that started with the full spread.
