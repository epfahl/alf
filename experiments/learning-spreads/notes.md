# Does learning help random networks, and does it spread?

The sparse world, with random networks, weights that are any number, half of the neurons adapting, and a third of the usual mutation. Offspring get the learned weights unless noted. The energy change is `ln(energy after / energy before)`. 40 populations per setting. Samples then met opponents in shared worlds of 5,000 ticks without mutation. Chance alone often gives anything from 14 to 26 of 40.

"Full wiring" means that every neuron receives from every input and neuron, with random weights.

## Fixed learning rates

How often samples came out ahead, of 40. The smell follower is the hand-wired one with weights of 1. The last two columns are at 30,000 ticks.

| Setting | Smell follower at 3,000, 10,000, 30,000 | Against evolved without learning | Against copies with learning turned off |
|---|---|---|---|
| no learning | 0, 8, 26 | | |
| rate 0.3 | 5, 23, 36 | 33 | 14 |
| rate 1 | 7, 24, 36 | 31 | 18 |
| rate 3 | 7, 20, 36 | 28 | 19 |
| rate 1, birth weights | 0, 6, 18 | 15 | 13 |
| full wiring, no learning | 1, 7, 33 | | |
| full wiring, rate 0.3 | 9, 34, 40 | 36 | 13 |
| full wiring, rate 1 | 7, 27, 35 | 27 | 6 |

## Evolving learning rates

The rate starts at 0 and changes at each split by noise with standard deviation 0.1. It can't go below 0, so chance alone raises it. In the control it changes too, but does nothing.

| Setting | Average rate at 3,000, 10,000, 30,000 | Middle half of populations at 30,000 | Against evolved without learning |
|---|---|---|---|
| evolving rate | 0.43, 0.70, 1.03 | 0.45 to 1.31 | 24 |
| control | 0.57, 1.01, 1.95 | 1.19 to 2.60 | 20 |
| full wiring, evolving rate | 0.32, 0.36, 0.34 | 0.25 to 0.37 | 33 |
| full wiring, control | 0.55, 1.12, 1.67 | 1.02 to 1.97 | 21 |

## Size of weights

Absolute values, averaged over populations at 30,000 ticks:

| Setting | Median | 5% are above |
|---|---|---|
| no learning | 0.82 | 2.5 |
| rate 0.3 | 1.07 | 3.6 |
| rate 1 | 1.44 | 5.4 |
| rate 3 | 2.00 | 8.3 |

They were still growing, more slowly.

## What it shows

- **Populations that learn and pass it on get better sooner,** and are still ahead after 30,000 ticks at rates of 0.3 and 1.
- **By then, learning is no help to the creature that does it.** Copies that can't learn did as well or better in every setting, and clearly better with full wiring at a rate of 1. The benefit is in the weights that were handed down.
- **Without handing them down, learning doesn't help.** With birth weights, learners did no better than creatures that evolved without learning.
- **Learning rates didn't rise more than by chance. They rose less.** Selection holds them down, most clearly with full wiring, where they stayed near 0.3. This doesn't show that learning is selected for. It shows that high rates are selected against.
- **Correction to the next point:** the opponents differ. Against the one of F24, evolution without learning does no better than before (`same-opponents`).
- **Evolution without learning did better than in F24:** 26 of 40 against 0 to 2. The networks here have weights that are any number, instead of -1 or 1. Other settings may differ too, and this wasn't tested by itself.

**What it can't tell:** learned weights that are handed down are also inherited variation. Populations may gain because learning changes weights in a useful direction, or only because it changes them more, which gives selection more to work with. The same doubt applies to the inherited weights in `learning-world`. The missing control has changes of the same size in random directions, for example by flipping the sign of each connection's change at random.
