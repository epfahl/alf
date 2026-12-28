# As networks grow, how well do mutation alone and learning cope?

Random networks with 6, 24, or 96 hidden neurons, and 3 incoming connections per neuron on average. They have about 40, 112, or 400 weights and biases. Food A gives 15 energy and food B costs 5. In one world that holds everywhere. In the other, the foods trade energies in half of the squares, with borders about 50 squares apart, and creatures can't sense which half they are in. 40 worlds for each case.

Three ways to change:

- **Mutation:** noise with a standard deviation of 0.1 on every weight and bias at each split.
- **Mutation, same total:** less noise per value in larger networks (0.060 with 24 hidden neurons, 0.032 with 96), so that the variance summed over all values is that of the smallest network.
- **Learning:** the same noise as "mutation", plus learning from energy changes, passed on to offspring.

In all three, each possible connection has a chance of 1/300 of being redrawn at a split.

## Habits after 10,000 ticks

How often creatures chose to eat when standing on nourishing food and on toxic food, over the last 500 ticks:

| World | Hidden neurons | Mutation | Mutation, same total | Learning |
|---|---|---|---|---|
| B toxic everywhere | 6 | 54% / 14% | the same case | 71% / 5% |
| B toxic everywhere | 24 | 49% / 30% | 46% / 28% | 58% / 19% |
| B toxic everywhere | 96 | 45% / 37% | 46% / 35% | 50% / 29% |
| Regions | 6 | 48% / 30% | the same case | 50% / 25% |
| Regions | 24 | 45% / 35% | 44% / 38% | 48% / 35% |
| Regions | 96 | 44% / 40% | 45% / 42% | 48% / 41% |

After 1,000 ticks, the figures with 6 hidden neurons and B toxic everywhere were 42% / 32% with mutation and 49% / 25% with learning. So networks with 96 hidden neurons had come about as far after 10,000 ticks as the smallest ones after 1,000.

Populations alive after 10,000 ticks: 39 or 40 of 40 with B toxic everywhere, and 25 to 32 of 40 with regions. No clear effect of size.

## Contests

Samples from two populations, 100 creatures each, in a new world for 3,000 ticks, without learning or mutation. How often the first came out ahead, for samples taken after 10,000 ticks:

| Contest | B toxic everywhere | Regions |
|---|---|---|
| Learning against mutation, 6 hidden | 29 of 39 | 17 of 27 |
| Learning against mutation, 24 hidden | 27 of 39 | 13 of 24 |
| Learning against mutation, 96 hidden | 29 of 39 | 13 of 25 |
| Learning against mutation with the same total, 24 hidden | 29 of 39 | 16 of 23 |
| Learning against mutation with the same total, 96 hidden | 29 of 40 | 16 of 23 |
| Same total against usual mutation, 24 hidden | 22 of 39 | 11 of 25 |
| Same total against usual mutation, 96 hidden | 20 of 39 | 13 of 25 |
| 24 hidden against 6, mutation | 12 of 39 | 10 of 24 |
| 96 hidden against 6, mutation | 8 of 39 | 6 of 26 |
| 24 hidden against 6, learning | 9 of 39 | 8 of 25 |
| 96 hidden against 6, learning | 4 of 39 | 5 of 30 |

## What it shows

- **Larger random networks adapted more slowly,** with or without learning, and lost to the smallest ones.
- **Learning helped at every size where B was toxic everywhere.** Its lead over mutation did not grow with size. With regions, no lead over the usual mutation was beyond chance.
- **The size of the noise was not the reason.** Keeping the total change constant made no clear difference.

## What it doesn't show

**It doesn't separate the number of values from how the networks are wired.** With 3 incoming connections per neuron, drawn from all senses and neurons, the senses get diluted. An eat neuron hears a given food sense directly in 3 of 16 random networks with 6 hidden neurons, 3 of 34 with 24, and 3 of 106 with 96. A missing direct connection is also less likely to appear by mutation. In larger networks, signals more often pass through several noisy neurons, one tick each. This could explain the whole effect of size.

**Neither task needs a large network.** Where B is toxic everywhere, one connection from food A to an eat neuron is enough. With regions, a memory might use more neurons, but a wired one gave little (`remembered-bite`). So this can't show what extra neurons are good for.

**10,000 ticks only.** In `two-foods`, mutation caught up with learning in how often creatures ate toxic food by 30,000 ticks, with 6 hidden neurons. Larger networks may catch up too.
