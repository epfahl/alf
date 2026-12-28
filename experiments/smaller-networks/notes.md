# Do creatures do better with fewer hidden neurons than the usual 6?

The same worlds and settings as `network-size`: food A gives 15 energy and food B costs 5, either everywhere, or traded in half of the squares with borders about 50 squares apart. Random networks with 0, 1, 3, or 6 hidden neurons have about 16, 20, 28, or 40 weights and biases. Creatures changed by mutation alone, or by mutation plus learning passed on to offspring. 40 worlds for each case, for 30,000 ticks.

With 0 hidden neurons, only the four action neurons are left. They can still connect to the senses, to each other, and to themselves, and about half of them adapt.

## Habits

How often creatures chose to eat when standing on nourishing food and on toxic food, over 500 ticks:

| World | Hidden neurons | Mutation, 10,000 ticks | Mutation, 30,000 | Learning, 10,000 | Learning, 30,000 |
|---|---|---|---|---|---|
| B toxic everywhere | 0 | 62% / 14% | 71% / 6% | 70% / 9% | 78% / 3% |
| B toxic everywhere | 1 | 55% / 16% | 64% / 6% | 71% / 4% | 77% / 2% |
| B toxic everywhere | 3 | 59% / 14% | 70% / 4% | 64% / 12% | 74% / 8% |
| B toxic everywhere | 6 | 54% / 14% | 66% / 7% | 71% / 5% | 76% / 3% |
| Regions | 0 | 46% / 29% | 56% / 19% | 56% / 22% | 64% / 15% |
| Regions | 1 | 46% / 26% | 53% / 17% | 57% / 19% | 60% / 14% |
| Regions | 3 | 56% / 26% | 60% / 14% | 54% / 22% | 58% / 15% |
| Regions | 6 | 48% / 30% | 51% / 24% | 50% / 25% | 56% / 16% |

Populations alive after 30,000 ticks: 38 to 40 of 40 with B toxic everywhere, and 25 to 32 of 40 with regions. No clear effect of size.

## Contests against creatures with 6 hidden neurons

100 creatures of each side in a new world for 3,000 ticks, without learning or mutation. How often the smaller networks came out ahead:

| World | Hidden neurons | Way | 1,000 ticks | 3,000 | 10,000 | 30,000 |
|---|---|---|---|---|---|---|
| B toxic everywhere | 0 | mutation | 24 of 38 | 19 of 38 | 20 of 38 | 22 of 38 |
| B toxic everywhere | 1 | mutation | 19 of 39 | 22 of 39 | 20 of 39 | 20 of 39 |
| B toxic everywhere | 3 | mutation | 17 of 39 | 21 of 39 | 18 of 39 | 26 of 39 |
| B toxic everywhere | 0 | learning | 16 of 39 | 15 of 39 | 14 of 39 | 16 of 39 |
| B toxic everywhere | 1 | learning | 19 of 39 | 20 of 39 | 14 of 39 | 20 of 39 |
| B toxic everywhere | 3 | learning | 16 of 39 | 14 of 39 | 16 of 39 | 18 of 39 |
| Regions | 0 | mutation | 10 of 28 | 12 of 26 | 14 of 26 | 14 of 25 |
| Regions | 1 | mutation | 13 of 29 | 15 of 29 | 16 of 27 | 17 of 27 |
| Regions | 3 | mutation | 14 of 27 | 15 of 28 | 14 of 27 | 15 of 27 |
| Regions | 0 | learning | 17 of 33 | 18 of 32 | 15 of 29 | 12 of 30 |
| Regions | 1 | learning | 15 of 32 | 19 of 33 | 20 of 32 | 24 of 32 |
| Regions | 3 | learning | 12 of 29 | 21 of 30 | 16 of 27 | 9 of 27 |

Learning against mutation at the same size, after 30,000 ticks with B toxic everywhere: 20 of 38, 25 of 39, 25 of 40, and 28 of 39 with 0, 1, 3, and 6 hidden neurons.

## What it shows

- **Smaller networks were neither clearly better nor clearly worse than 6 hidden neurons,** at any of the four times. The largest lead was 24 of 32, for 1 hidden neuron with learning in worlds with regions. With 48 comparisons in the table, one like that is weak evidence.
- **So hidden neurons bought nothing in these worlds.** Four action neurons, wired to the senses and to each other, evolved to do as well as ten neurons.
- **The cost of size starts above 6.** In `network-size`, 24 and 96 hidden neurons did worse than 6 over 10,000 ticks.

**Limits:** differences of up to about 12 of 40 are within chance, so a small effect would go unseen. Contests ran without learning. Only these two worlds.
