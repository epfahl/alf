# Does it help if biases learn too?

A bias learns as if it were the weight of a connection that always carries 1. 40 seeds.

## One creature alone

The world and creature of `learning-lab`: plenty of energy, sparse food, no splitting, aging, or mutation. Meals per 1,000 ticks over the last 4,000 of 20,000 ticks:

| To learn | Rate | Biases fixed | Biases learn | Fixed, minus average | Learn, minus average |
|---|---|---|---|---|---|
| smell | none | 18 | | | |
| smell | 0.3 | 67 | 5 | 60 | 7 |
| smell | 1 | 81 | 6 | 83 | 5 |
| smell | 3 | 86 | 3 | 88 | 2 |
| eating and smell | none | 9 | | | |
| eating and smell | 0.3 | 61 | 3 | 53 | 4 |
| eating and smell | 1 | 75 | 2 | 77 | 3 |
| eating and smell | 3 | 79 | 2 | 75 | 1 |

"Minus average" learns from how the energy change differs from its average over about 100 ticks.

With smell to learn, half of the biases ended beyond about 1.4 to 4 in size. At 1, a neuron with no other signal fires 98% of the time, or 2%. In every group, 34 or more of the 40 creatures had a bias for moving beyond 1, and the same for turning. 14 to 23 of 40 ate nothing at all in the last stretch.

## Populations that pass on what they learn

The sparse world of `learning-spreads`, from random networks. Contests are without learning. How often samples came out ahead, of 40, at 10,000 and 30,000 ticks:

| Setting | Biases fixed, against the careful follower | Biases learn, against the same | Biases learn, against fixed |
|---|---|---|---|
| rate 0.3 | 1, 25 | 6, 20 | 19, 15 |
| rate 1 | 7, 30 | 2, 6 | 5, 6 |
| full wiring, rate 0.3 | 19, 36 | 22, 36 | 23, 20 |

## What it shows

- **Alone, learned biases ruin a creature.** They drift until its neurons nearly always fire, or never do. Then it does the same thing whatever it senses. It also stops learning, because the rule needs a neuron to sometimes do the unexpected.
- **Why biases and not weights:** a bias takes part in every tick, so it is moved by every cost. A weight only moves when its sender sends something. This is an explanation, not something tested.
- **Subtracting the average doesn't help.**
- **In populations,** selection removes the creatures that this ruins. At a rate of 0.3 it makes no clear difference, and at 1 it does clear harm.
- **Learning didn't teach creatures not to eat where there is no food.** With fixed biases, evolution does: 1% to 2% at the end, against 15% in the creature alone.

**Limits:** weights and biases had the same rate. A lower one for biases is tested in `slow-biases`.
