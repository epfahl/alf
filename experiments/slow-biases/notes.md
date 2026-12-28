# Does it help if biases learn, but more slowly than weights?

A bias learns by the same rule as the weight of a connection that always carries 1. Here its rate is the learning rate times a **share**. At a share of 0 it is fixed, and at 1 it learns as fast as a weight, as in `learning-biases`. 40 seeds.

## One creature alone

The world of `learning-lab`: plenty of energy, sparse food, no splitting, aging, or mutation. Meals per 1,000 ticks over the last 4,000 of 100,000 ticks:

| Start | Rate | Fixed | 0.003 | 0.01 | 0.03 | 0.1 | 1 |
|---|---|---|---|---|---|---|---|
| smell to learn | 0.3 | 91 | 105 | 108 | 91 | 41 | 5 |
| smell to learn | 1 | 89 | 103 | 96 | 63 | 10 | 5 |
| eating and smell to learn | 0.3 | 87 | 101 | 105 | 80 | 20 | 1 |
| eating and smell to learn | 1 | 91 | 92 | 93 | 55 | 7 | 1 |
| good weights, bad biases | 0.3 | 6 | 6 | 11 | 21 | 15 | 5 |
| good weights, bad biases | 1 | 5 | 17 | 38 | 31 | 6 | 3 |

"Bad biases" means that each of the four was moved up or down by 1.

How often creatures chose to eat where there was no food, with smell to learn and a rate of 1:

| After | Fixed | 0.003 | 0.01 |
|---|---|---|---|
| 20,000 ticks | 15% | 8% | 5% |
| 100,000 ticks | 15% | 2% | 1% |

## Populations that pass on what they learn

The sparse world from random networks, learning at a rate of 1, and noise of 0.1 in weights and biases at each split. Contests are without learning. How often samples came out ahead, of 40, at 3,000, 10,000, and 30,000 ticks:

| Share | Against the careful follower | Against fixed biases |
|---|---|---|
| 0 | 0, 11, 28 | |
| 0.01 | 0, 8, 28 | 14, 15, 14 |
| 0.03 | 0, 11, 30 | 18, 20, 21 |
| 0.1 | 0, 8, 25 | 20, 15, 13 |

## What it shows

- **Alone, slow bias learning helps.** At a share of 0.01, creatures learned to stop eating where there is no food, which fixed biases never allowed. They found as much food as with fixed biases, or more: clearly more at a rate of 0.3 (28 of 40 seeds in both starts), and not clearly more at 1.
- **It can repair bad biases, but not reliably.** At a rate of 1 and a share of 0.01, creatures averaged 38 meals instead of 5, but 10 of 40 still ate nothing at the end.
- **Fast bias learning does harm,** and more so over time. At a rate of 1 the harm starts at a share of 0.03, and at 0.3 it starts at 0.1.
- **It is slow.** Most of the gain comes after 20,000 ticks, and a creature in the evolving world lives about 55 ticks between splits. There it can only matter by being passed on.
- **In populations it makes no clear difference.** Evolution already sets the biases: creatures with fixed ones ate on 1.4% of ticks without food.

**Limits:** populations were tested in one world whose rules don't change, with sparse wiring and one learning rate.
