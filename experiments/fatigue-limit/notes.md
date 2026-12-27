# What does a fatigue limit do?

40 seeds, 20,000 ticks of evolution, then 10,000 ticks in shared worlds. The control has a sixth input that tells it nothing new, a second copy of energy.

**The limit makes creatures rest more and spend less**, so the same food supports more of them. These creatures can't sense how tired they are:

| | Creatures | Chose rest | Forced to rest | Energy per creature per tick | Survived |
|---|---|---|---|---|---|
| No limit | 136 | 19% | - | 1.15 | 40 of 40 |
| Forced rest recovers 2, as a chosen rest does | 145 | 25% | 8% | 1.04 | 39 of 40 |
| Forced rest recovers 1 (default) | 147 | 29% | 9% | 1.00 | 38 of 40 |
| Forced rest recovers 0.25 | 153 | 35% | 6% | 0.98 | 11 of 40 |

**Sensing stamina (`10 - fatigue`) gave no clear advantage in this time.** The current program leaves this part out:

| Forced rest recovers | Ahead of those that can't sense it | Ahead of the control |
|---|---|---|
| 2 | 18 of 39 | 20 of 40 |
| 1 | 15 of 37 | 20 of 35 |
| 0.25 | too few survivors | too few survivors |

`hand-wired-pacing` and `evolved-pacing` look into why.
