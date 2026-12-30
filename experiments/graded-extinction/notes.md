# Do populations with graded neurons die out more often early on than those with on/off neurons?

**Yes, clearly, in both worlds.** So on/off neurons were not removed yet, as decided before the run.

400 random populations of each kind ran for 5,000 ticks in each world, without learning. The worlds are those of `graded-outputs`.

| World | Graded, died out | On/off, died out | Difference (standard error) |
|---|---|---|---|
| Default | 169 of 400 | 122 of 400 | 11.7 percentage points (3.4) |
| Sparse | 43 of 400 | 3 of 400 | 10.0 percentage points (1.6) |

The limit was 3 standard errors.

## A likely cause: random graded creatures are more decisive

- **At first, graded creatures on food tried to eat less often.** Over the first 100 ticks it was 6% of the time in the default world and 7% in the sparse one, against 15% and 17% for on/off creatures. They hardly waited more (9% against 6% to 7%), so waiting isn't the cause.
- **Populations that ate less at first died out more.** In the sparse world, 28 of the 100 graded populations that ate least died out, and none of the 100 that ate most.
- **Why they eat less.** A softmax over scores that are far apart picks the highest almost every time. So most random graded creatures nearly always eat on food, or nearly never. When several on/off neurons fire, one action is picked at random, so more creatures eat at least now and then. A rough calculation with 20,000 random creatures (not a committed program) gave the same average chance of eating on food for both kinds, 23%. But 38% of graded creatures ate at least 5% of the time, against 65% of on/off ones. So fewer graded creatures can live on food at all, and the population starts smaller.

This cause fits the numbers, but wasn't tested by changing it.
