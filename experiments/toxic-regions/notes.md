# Which search copes best when the toxic food depends on the place?

In half of the squares, food A gives 15 energy and food B costs 5. In the other half, food A costs 5 and food B gives 15. Creatures sense which food is on their square, but not which half they are in. Three kinds of populations started from random networks, 60 of each:

- **mutation 0.1:** at each split, noise with a standard deviation of 0.1 is added to every weight and bias
- **mutation 0.3:** the same, with 0.3
- **learning:** mutation 0.1, and learning at a rate of 1 that offspring inherit

"Borders every 50 squares" is the average distance between borders along a straight line (3 times the correlation length: 16, 8, and 4). "Same everywhere" means that food B is toxic in the whole world.

## Survival

Populations alive after 30,000 ticks, of 60:

| Borders | Mutation 0.1 | Mutation 0.3 | Learning |
|---|---|---|---|
| same everywhere | 58 | 60 | 57 |
| every 50 squares | 39 | 36 | 47 |
| every 25 squares | 32 | 28 | 37 |
| every 13 squares | 22 | 13 | 24 |

## Eating nourishing and toxic food

How often creatures chose to eat when standing on nourishing food, and when standing on toxic food. "At home" is the last 1,000 of 30,000 ticks. "Moved" means that 100 creatures from each population were put at random places in a new world with different regions, and watched for 50 ticks without learning or mutation.

| Borders | Population | At home: nourishing | At home: toxic | Moved: nourishing | Moved: toxic |
|---|---|---|---|---|---|
| same everywhere | mutation 0.1 | 64% | 7% | 64% | 7% |
| same everywhere | mutation 0.3 | 64% | 9% | 63% | 10% |
| same everywhere | learning | 72% | 3% | 72% | 3% |
| every 50 squares | mutation 0.1 | 52% | 22% | 37% | 28% |
| every 50 squares | mutation 0.3 | 49% | 23% | 36% | 30% |
| every 50 squares | learning | 57% | 16% | 36% | 25% |
| every 25 squares | mutation 0.1 | 50% | 28% | 35% | 30% |
| every 25 squares | mutation 0.3 | 51% | 26% | 37% | 29% |
| every 25 squares | learning | 57% | 25% | 34% | 26% |
| every 13 squares | mutation 0.1 | 51% | 36% | 35% | 30% |
| every 13 squares | mutation 0.3 | 48% | 34% | 33% | 30% |
| every 13 squares | learning | 54% | 33% | 30% | 28% |

The line of an average living creature crossed 1 to 3 borders in those 1,000 ticks with borders every 50 or 25 squares, and 4 to 5 with borders every 13.

## Contests

In new worlds with other regions of the same size. Mutation of 0.1 went on for both sides, and learners kept learning. How often the first came out ahead, with samples from 10,000 and 30,000 ticks:

| Borders | Learning against mutation 0.1 | Learning against mutation 0.3 | Learning against own copies that stop learning |
|---|---|---|---|
| same everywhere | 44, 40 of 57 | 43, 40 of 57 | 28, 33 of 57 |
| every 50 squares | 29, 21 of 38 | 26 of 35, 25 of 36 | 21, 30 of 47 |
| every 25 squares | 27 of 33, 22 of 31 | 18, 19 of 27 | 20 of 36, 18 of 33 |
| every 13 squares | 8 of 21, 8 of 19 | 4 of 8, 6 of 10 | 9 of 17, 7 of 16 |

## What it shows

- **Creatures became fitted to the region they lived in. They did not become able to handle both regions.** With borders every 50 squares, creatures with learning ate nourishing food 57% of the time and toxic food 16% at home. In a new world the same creatures ate nourishing food 36% of the time and toxic food 25%.
- **Smaller regions were harder.** At home, creatures told nourishing from toxic food less well, and fewer populations survived.
- **With learning, creatures at home told the two apart better than with mutation alone,** at every region size: the difference between the two eating rates was 42 points against 30, 32 against 22, and 20 against 15. The last is within chance.
- **Learning won most contests except with the smallest regions,** where there was no clear winner and few populations left to compare.
- **Learning during the contest itself made no clear difference.** Learners did not clearly beat copies of themselves that stopped learning. Their advantage was in the networks they brought along.
- **Mutation of 0.3 was no better than 0.1** in any world.

**Limits:** the moved creatures could not learn, so the test shows what their inherited networks do, not whether they would relearn. Only survivors were compared, and in worlds with small regions most populations died out. A creature might handle both regions by remembering what its last bite did. Whether today's neurons can do that hasn't been tested.
