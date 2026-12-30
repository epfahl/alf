# Does evolution find creatures that combine two senses, where that pays a lot?

**No. After 100,000 ticks, none of the creatures tested in any surviving population combined them, with 0 or with 6 hidden neurons.**

The world is that of `ground-and-food`: the ground decides which of two foods gives 15 energy and which costs 15. Hand-wired creatures that ate only the good food took over nearly every world there (F53). Here 120 populations of each kind started from random networks and evolved by mutation and learning that is passed on.

At 10,000, 30,000, and 100,000 ticks, 10 creatures of each living population were tested. 100 copies of each lived in a new world for 200 ticks, without mutation or learning. The score is how often a creature eats on good food, for the food where that is lower, less how often it eats on bad food, for the food where that is higher. A creature combines the senses if its score is above 0.25. Of two hand-wired creatures that do so, one scored 0.50, and the other 0.37 at a correlation length of 4 and 0.36 at 16.

## After 100,000 ticks

| Correlation length | Hidden | Populations alive, of 120 | Creatures that combine | Best score | Eats good A | Good B | Bad A | Bad B |
|---|---|---|---|---|---|---|---|---|
| 4 | 6 | 19 | 0 of 190 | 0.06 | 71% | 28% | 63% | 26% |
| 4 | 0 | 33 | 0 of 330 | 0.00 | 64% | 31% | 36% | 26% |
| 16 | 6 | 69 | 0 of 690 | 0.06 | 53% | 39% | 48% | 37% |
| 16 | 0 | 93 | 0 of 930 | 0.02 | 52% | 42% | 44% | 39% |

The earlier ticks gave no combining creature either.

In shared worlds, creatures with 6 hidden neurons ended with 42.5% of the living (standard error 9.2 percentage points) against creatures with 0 at a correlation length of 4, and 43.0% (2.9) at 16. Neither is clearly below half by the limit of 3 standard errors.

## What creatures did instead

Most ate one food and ignored the ground. They ate A on good and bad ground alike, or B on good and bad ground alike.

## Seen afterwards, not decided beforehand

- **Some creatures used the ground for one food.** They ate A more than a quarter of the time where A was good, and nothing else that often. At a correlation length of 4 they were 30% of the creatures tested in an average population with 0 hidden neurons (standard error 8), and 5% (5) with 6. At 16 they were 7% (2) and 3% (1).
- **Fewer populations with 6 hidden neurons survived.** At a correlation length of 16, 69 of 120 were alive after 100,000 ticks, against 93 of 120 with 0. The difference is 20 percentage points (standard error 6). At 4 it is 12 (5).

## Limits

- Only 10 creatures were tested in each population, so a rare combining creature could have been missed. None had spread.
- Why evolution didn't find the combination is not tested. Creatures wired to combine the senses were only ever compared with other hand-wired creatures, half of the population from the start.
