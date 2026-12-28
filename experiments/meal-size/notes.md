# Does learning do more when meals are smaller and more frequent?

The sparse world, but each piece of food holds less energy and grows proportionally more often, so the same energy grows per tick. The sense of smell is less sensitive and each meal wears the ground less, both in proportion. Random networks at the start, noise of 0.1 at each split, 10,000 ticks, 40 seeds.

A life lasts from a split to the next split or to death. Meals of 7.5 were dropped after a pilot, because few random populations survived.

| Energy per meal | Meals per life | Populations alive at the end, without learning | With learning passed on |
|---|---|---|---|
| 30 | 2.4 | 40 of 40 | 40 of 40 |
| 15 | 7.5 | 40 of 40 | 40 of 40 |
| 10 | 14.5 | 24 of 40 | 38 of 40 |

Contests were in the world the creatures came from, without mutation, and learners kept learning. How often learners came out ahead at 3,000 and 10,000 ticks, of 40 unless given:

| Energy per meal | Learning | Against creatures that evolved without learning | Against copies of themselves that don't learn |
|---|---|---|---|
| 30 | not passed on, rate 1 | 12, 16 | 6, 12 |
| 30 | not passed on, rate 4 | 4, 9 | 2, 6 |
| 30 | passed on, rate 1 | 31, 24 | 15, 16 |
| 15 | not passed on, rate 1 | 19, 18 | 13, 9 |
| 15 | not passed on, rate 4 | 13, 9 | 6, 5 |
| 15 | passed on, rate 1 | 30, 31 | 19, 27 |
| 10 | not passed on, rate 1 | 7 of 15, 7 of 15 | 1 of 14, 5 of 15 |
| 10 | not passed on, rate 4 | 3 of 11, 3 of 9 | 2 of 11, 1 of 9 |
| 10 | passed on, rate 1 | 17 of 23, 17 of 23 | 10 of 23, 13 of 23 |

## What it shows

- **Learning that isn't passed on never helped,** even with 7 or 14 meals per life. It mostly did harm: learners usually lost to copies of themselves that don't learn, and more so at the higher rate.
- **Learning that is passed on kept its lead when meals were smaller.** With meals of 30, it was ahead at 3,000 ticks but not clearly at 10,000 (24 of 40). With meals of 15 it was still ahead at 10,000 (31 of 40).
- **It also helped populations last.** With meals of 10, 38 of 40 survived with it and 24 of 40 without.
- **So the lessons add up over many lives, not within one.**

**Limits:** one world whose rules don't change. Smaller meals also make it a different world: food covers more squares, there are fewer creatures, and more of the energy eaten goes to the cost of eating. So the differences may not come from the number of meals alone.
