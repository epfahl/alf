# Should a split change a few weights and biases, or all of them? And does mutation do as well as learning?

The sparse world, from random networks with real weights and half of the neurons adapting. A third of the usual chance that connections are redrawn (about 0.5 per split). 40 populations per setting.

A network starts with about 40 weights and biases. Where about 2 of them change instead of all, each change is sqrt(20) times larger, so that the total variance is the same. The first two rows and so on are matched this way. Learning is at a rate of 1, passed on, with fixed biases, as in `same-opponents`.

Contests are without learning or mutation. How often samples came out ahead, of 40, at 3,000, 10,000, and 30,000 ticks. Chance alone often gives 14 to 26 between equals.

| What changes at a split | Size (standard deviation) | Against the careful follower | Against learning (first row) |
|---|---|---|---|
| all, with learning | 0.033 | 0, 8, 26 | |
| all | 0.033 | 0, 1, 6 | 5, 8, 5 |
| 2 | 0.148 | 0, 0, 8 | 4, 7, 12 |
| all | 0.1 | 0, 4, 22 | 13, 19, 22 |
| 2 | 0.447 | 0, 6, 23 | 11, 16, 19 |
| all | 0.3 | 0, 2, 18 | 11, 19, 18 |
| 2 | 1.342 | 2, 9, 24 | 13, 18, 25 |
| 2, with learning | 0.447 | 1, 13, 28 | 18, 19, 24 |

- **How much changes matters. How it is spread doesn't, much.** At the same total variance, changing 2 values did about as well as changing all of them. At the largest size 2 may be better (24 against 18), but that is within chance.
- **The earlier size for weights and biases, 0.033, was too small.** Three times more did far better.
- **With enough mutation, evolution without learning catches up with learning** by 10,000 ticks, and reaches the best hand-wired creature by 30,000.
- **Learning is faster at the start.** At 3,000 ticks it was ahead of every setting without it, most clearly of the smallest sizes.
- **Learning together with larger mutation** was best against the careful follower, but not by more than chance.

**Limits:** one world, whose rules never change. Only sparse wiring: learning did best with every connection present (`same-opponents`), and that wasn't compared with more mutation. Settings weren't compared with each other directly, only through the same opponents. The chance of redrawing connections wasn't varied.
