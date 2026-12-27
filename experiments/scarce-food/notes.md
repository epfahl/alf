# What happens as food grows more slowly?

40 seeds at each growth rate, the same rate everywhere, evolved for 50,000 ticks with fatigue on and sensed. A rate is the chance per tick that a square without food gains some.

| Rate | Creatures | Squares with food | Populations left | Last extinction |
|---|---|---|---|---|
| 0.004 | 318 | 1,833 | 40 of 40 | - |
| 0.002 (default) | 157 | 1,879 | 39 of 40 | tick 607 |
| 0.001 | 76 | 2,039 | 25 of 40 | tick 1,200 |
| 0.0005 | 37 | 2,180 | 14 of 40 | tick 8,045 |
| 0.00025 | 19 | 2,195 | 2 of 40 | tick 48,590 |

- **Slower growth means fewer creatures, not harder lives.** Halving the rate halves the population. The food left on the ground barely changes, and neither do the shares of time spent resting or eating. The population shrinks until each creature finds about as much as before.
- **Extinction comes mostly in the first crash,** before a population has evolved. At the lowest rate, 20 creatures are few enough to die out later by bad luck.
- **Populations differ in strength.** Each pair of populations met in two separate worlds. At 0.002 the same one won both in 94 of 114 pairs; luck alone would give about 57. At 0.004 it was 103 of 120, and at 0.001, 35 of 44. Too few survived at the lower rates to say.

**Limit of the test:** evolved creatures lived at least 2,000 ticks in every population at 0.001 and above, where the test stops counting. Random ones lived about 70. So lifetime tells evolved from random, but not good from better.
