# Do creatures come to tell two foods apart, by what each is worth?

Food A always gives 15 energy. Food B costs 15, gives nothing, or gives 15, in worlds that are otherwise the same. Each kind has its own fertile ground. Creatures can sense whether each kind is on their square and how strongly it smells there, and start with random networks. 40 seeds. "Learning" means at a rate of 1, passed on to offspring.

## Habits

To measure them, 100 creatures from each population were put in a fresh world of the same kind for 1,000 ticks, without learning or mutation. How often they chose to eat, on average over populations, given what was on their square:

| B is worth | Learning | On A, start | On B, start | On neither, start | On A, 30,000 ticks | On B, 30,000 | On neither, 30,000 |
|---|---|---|---|---|---|---|---|
| -15 | no | 35% | 21% | 39% | 67% | **6%** | 8% |
| -15 | yes | 35% | 21% | 39% | 75% | **5%** | 5% |
| 0 | no | 35% | 27% | 37% | 68% | **6%** | 5% |
| 0 | yes | 35% | 27% | 37% | 72% | **5%** | 4% |
| 15 | no | 39% | 40% | 40% | 67% | **66%** | 5% |
| 15 | yes | 39% | 40% | 40% | 71% | **69%** | 2% |

At the start, creatures eat toxic B less than anything else. They are random, but the ones that eat it soon die and leave the average.

How fast eating B fell where it is toxic:

| Learning | 1,000 ticks | 3,000 | 10,000 | 30,000 |
|---|---|---|---|---|
| no | 31% | 24% | 17% | 6% |
| yes | 24% | 13% | 7% | 5% |

Populations alive at the end where B is toxic: 34 of 40 without learning, 39 of 40 with. Everywhere else all 40 survived.

## Contests

Samples from 30,000 ticks, without learning or mutation. How often the first came out ahead:

| Contest | World where B is toxic | World where B gives 15 |
|---|---|---|
| raised with toxic B, against raised with nourishing B, no learning | 22 of 34 | 0 of 34 |
| the same, with learning | 29 of 39 | 0 of 39 |

| Contest | B costs 15 | B gives 0 | B gives 15 |
|---|---|---|---|
| raised with learning, against without | 21 of 33 | 22 of 40 | 32 of 40 |

Against the careful follower, which was wired by hand, senses only A, and so hardly ever eats B, in the world where B is toxic: 7 of 34 without learning, and 21 of 39 with.

## What it shows

- **Yes. Creatures come to eat what pays.** From the same random start, they ended up eating B as readily as A where both nourish, and almost never where B is toxic. Nothing told them which it was.
- **Toxic and worthless foods are treated alike.** Trying to eat costs energy, so a bite that gives nothing is worth avoiding too. On either, creatures ate about as often as on an empty square. They ignore B rather than specially refuse it.
- **The habits belong to the world they grew up in.** Those raised with toxic B always lost where B nourishes. Where B is toxic, they usually won.
- **Learning that is passed on gets there about three times sooner,** and both ways arrive at much the same habits.
- **No sign of steering away from B by its smell.** Creatures were no farther from toxic B at the end than from worthless B.

**Limits:** telling the foods apart is easy here, because each has a sense of its own. A creature that never connects "B here" to eating already ignores it.
