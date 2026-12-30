# Do creatures do better if neurons output a ReLU instead of a sigmoid?

**No clear difference, by the limits set beforehand. The sigmoid stays the default, and the ReLU stays an option.**

`x` is a neuron's total and bias, less what it is used to. A sigmoid neuron outputs `1 / (1 + exp(-4 x))`. A ReLU outputs `max(0, x)`, up to 10. The chance of an action follows from `x` in both kinds, so they differ only in what neurons pass on to each other.

60 populations of each of three kinds evolved from random networks for 50,000 ticks, by mutation and learning that is passed on, in the two worlds of `hidden-neurons`. The sigmoid populations are the same as there, because seeds and settings are the same.

## Contests

100 creatures with ReLUs and 6 hidden neurons shared a new world with 100 of another kind for 3,000 ticks, without mutation or learning. The share of the living that had ReLUs at the end, with the standard error in brackets:

| World | Against | Evolved for 10,000 ticks | 50,000 ticks |
|---|---|---|---|
| B toxic everywhere | sigmoid, 6 hidden | 49% (5) | 56% (5) |
| B toxic everywhere | sigmoid, 0 hidden | 44% (5) | 49% (5) |
| Regions | sigmoid, 6 hidden | 47% (4) | 45% (4) |
| Regions | sigmoid, 0 hidden | 40% (4) | 41% (4) |

The limit was 3 standard errors from 50% after 50,000 ticks. The largest difference there is 2.3, in regions against no hidden neurons.

## Habits after 50,000 ticks

| World | Kind | Ate on nourishing / toxic food | Alive |
|---|---|---|---|
| B toxic everywhere | ReLU, 6 hidden | 94% / 1% | 59 of 60 |
| B toxic everywhere | sigmoid, 6 hidden | 96% / 1% | 59 of 60 |
| B toxic everywhere | sigmoid, 0 hidden | 96% / 0% | 60 of 60 |
| Regions | ReLU, 6 hidden | 77% / 13% | 48 of 60 |
| Regions | sigmoid, 6 hidden | 81% / 11% | 44 of 60 |
| Regions | sigmoid, 0 hidden | 83% / 10% | 54 of 60 |

## What it shows

- **ReLUs and sigmoids did about equally well.** The two worlds point in opposite directions.
- **Hidden neurons don't pay with ReLUs either.** In regions they may cost a little, as with sigmoids. That hint isn't independent of the one in `hidden-neurons`, because the populations without hidden neurons are the same.

**Limits:** these worlds don't reward signals between neurons, so they can hardly tell output functions apart. A world in which hidden neurons pay would be a better test. Not tested: evolving without learning, other caps, and ReLUs without hidden neurons.
