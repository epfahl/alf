# What does death from old age change?

40 seeds for each kind of world, evolved for 30,000 ticks. The world is `uneven-config.json`: strongly uneven ground, and food that decays. Lifespans follow a Weibull distribution: a creature that never starves or splits lives to at least age `a` with probability `exp(-(a / scale)^shape)`.

Averages over surviving populations, for the last 3,000 ticks. Rates are per 1,000 creature-ticks, where one creature alive for one tick is one creature-tick. A split counts as two births. "Rich ground" regains food with a chance of at least 0.1 per tick on an empty square. "Oldest" is the age of the oldest creature at the end.

| Scale, shape | Survived | Creatures | Births | Starved | Died of age | Oldest | Generation | Births on rich ground | Energy on rich ground |
|---|---|---|---|---|---|---|---|---|---|
| no old age | 34 | 421 | 4.1 | 2.0 | 0 | 22,718 | 134 | 0.6 | 4,521 |
| 2000, 1 | 28 | 404 | 4.5 | 1.7 | 0.49 | 3,454 | 152 | 1.7 | 525 |
| 500, 3 | 29 | 411 | 5.3 | 1.8 | 0.82 | 652 | 211 | 3.0 | 150 |
| 1000, 3 | 36 | 433 | 4.4 | 1.9 | 0.26 | 1,201 | 170 | 1.8 | 244 |
| 2000, 3 | 36 | 415 | 4.0 | 1.9 | 0.09 | 2,268 | 145 | 1.1 | 424 |
| 4000, 3 | 35 | 426 | 4.0 | 1.9 | 0.03 | 4,431 | 139 | 0.8 | 771 |
| 8000, 3 | 35 | 432 | 3.9 | 1.9 | 0.02 | 8,230 | 137 | 0.7 | 1,375 |

- **Without old age, some creatures are close to immortal.** In 26 of 34 surviving populations, the oldest creature was over 20,000 ticks old. Creatures on rich ground held 4,521 energy on average, though 120 is enough to be sure of splitting. They had no room to.
- **Old age brings turnover to rich ground.** With scale 1,000 and shape 3, births there tripled. Comparing the same seeds with and without old age, births on rich ground were higher in 25 of 32, and more generations had passed in 27 of 32.
- **Rich ground stays packed.** 70 to 79% of creatures there had no free neighboring square, with or without old age. Vacated squares are soon filled.
- **Little else changes.** Population size and starvation were about the same in every world.
- **Survival:** 36 of 40 at scales 1,000 and 2,000 with shape 3, against 34 without old age: no real difference. It was lowest for a constant chance of dying (28) and for the shortest lifespan (29). Those two may be worse, but 40 seeds can't settle it.
- **No sign that old age makes better competitors.** Populations that evolved with it met populations that evolved without it, in both kinds of world. They were ahead in 12 to 16 of 22 to 29 shared worlds, about what luck gives.
