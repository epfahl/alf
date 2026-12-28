# Would following a smell help evolved creatures, if they were given the wiring?

Creatures evolved for 30,000 ticks compete for 5,000 ticks against copies of themselves that differ only in wiring added by hand, with no mutation. Each addition is also tried as its mirror image, which leads away from food. That disturbs a network just as much, so a difference between the two is due to direction. The same additions are tried on the simple hand-wired wanderer of `smell-steps`, where smell is known to help.

Additions either connect smell straight to the neurons for moving, or go through new hidden neurons that adapt at a rate of 0.2. Biases are corrected for what the addition brings on average.

How often the changed creatures came out ahead, following smell and then its mirror image:

| Addition | Default world, evolved (of 26) | Sparse, evolved (of 40) | Sparse, evolved with adapting neurons (of 40) | Sparse, simple (of 40) |
|---|---|---|---|---|
| nothing (control) | 11 | 20 | 18 | 19 |
| smell straight to moving | 8, 11 | 25, 17 | 22, 15 | 37, 1 |
| to moving, 1 new neuron | 2, 2 | 11, 8 | 8, 9 | 35, 3 |
| to turning, 1 new neuron | 13, 5 | 24, 15 | 18, 14 | 9, 1 |
| to both, 1 new neuron | 5, 1 | 15, 7 | 8, 3 | 5, 1 |
| to both, 3 new neurons | 1, 0 | 2, 0 | 1, 0 | 4, 0 |

And when evolved creatures met hand-wired ones, how often the hand-wired came out ahead:

| Hand-wired | Default, evolved | Sparse, evolved | Sparse, evolved with adapting neurons |
|---|---|---|---|
| wanderer, can't smell | 9 of 26 | 29 of 40 | 29 of 40 |
| follows smell | 22 of 26 | 40 of 40 | 40 of 40 |

- **The connection that wins in simple creatures does little in evolved ones.** Straight to moving, it won 37 of 40 in simple creatures, but 25 and 22 of 40 in evolved ones. It still did better than its mirror image (47 against 32 of 80 where food is sparse), so the direction matters a little.
- **Evolved creatures are poor in general.** Where food is sparse, they lose to a hand-wired wanderer that can't smell, in 29 of 40 worlds, and always to one that follows smell. That one has 4 neurons and no hidden ones.
- **New noisy neurons do harm.** Going through hidden neurons mostly made evolved creatures worse, in both directions.

**Limits:** additions that steer turning through a hidden neuron lost even in simple creatures, so those rows don't tell whether smell would help. The hand-wired creatures had their wandering tuned against each other. Biases of evolved creatures weren't tuned after an addition, only corrected for the average.
