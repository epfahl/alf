# Can a creature remember what its last bite did, and does that pay?

The world of `toxic-regions`: food A gives 15 energy and food B is toxic, and in half of the squares it is the other way around. A toxic bite costs 5 energy, or 15 in a second set of worlds. Creatures sense which food is on their square, but not which half they are in. 40 worlds for each case.

All creatures here are wired by hand from the kinds of neurons that evolved creatures have. They wander by the smell of both foods in the same way, and differ only in what they eat:

- **Eats only A.**
- **Half and half:** 50 creatures that eat only food A and 50 that eat only food B.
- **Eats both.**
- **Remembers:** eats both foods until one hurts it. Then it eats only the other food, until that one hurts it.
- **Remembers for a while:** the same, but it forgets a toxic bite after 55 ticks on average.

The memory takes 9 hidden neurons. One fires when energy drops by more than 4 in a tick. Six work out which food was bitten. Two, one per food, keep themselves on once they fire, through a connection to themselves. Evolved creatures in our experiments have 6 hidden neurons.

## Does the memory work?

Yes. In a separate check of single creatures (an earlier version of the wiring, not part of this program), one toxic bite was enough. After the first 200 ticks the creatures never ate toxic food, and always ate nourishing food. That was in worlds where the toxic food was the same everywhere, and without splitting.

## Habits of whole populations

Started from 100 copies, over ticks 2,000 to 3,000, with splitting and without mutation or learning. How often creatures ate when standing on nourishing and on toxic food, with borders about 50, 25, and 13 squares apart:

| A toxic bite costs | Creature | Nourishing: 50, 25, 13 | Toxic: 50, 25, 13 |
|---|---|---|---|
| 5 | half and half | 86%, 77%, 69% | 8%, 17%, 30% |
| 5 | eats both | 100% | 100% |
| 5 | remembers | 86%, 76%, 58% | 9%, 10%, 12% |
| 5 | remembers for a while | 89%, 81%, 66% | 16%, 16%, 18% |
| 15 | half and half | 90%, 84%, 78% | 6%, 14%, 25% |
| 15 | eats both | 100% | 100% |
| 15 | remembers | 90%, 82%, 68% | 11%, 12%, 16% |
| 15 | remembers for a while | 93%, 87%, 75% | 20%, 20%, 22% |

## Contests

100 creatures of each side in one world for 5,000 ticks. How often the first came out ahead. "Same everywhere" means that food B is toxic in the whole world.

| A toxic bite costs | Contest | Same everywhere | 50 squares | 25 | 13 |
|---|---|---|---|---|---|
| 5 | remembers, against half and half | 20 of 40 | 15 of 40 | 17 of 39 | 8 of 37 |
| 5 | remembers, against eats both | 29 of 40 | 17 of 40 | 14 of 39 | 0 of 40 |
| 5 | remembers for a while, against half and half | 16 of 40 | 21 of 40 | 21 of 39 | 18 of 39 |
| 5 | remembers for a while, against eats both | 31 of 40 | 22 of 40 | 13 of 39 | 3 of 39 |
| 5 | remembers for a while, against remembers | 13 of 40 | 25 of 40 | 27 of 39 | 28 of 37 |
| 5 | remembers for a while, against evolved with learning | 20 of 39 | 28 of 32 | 26 of 29 | 13 of 14 |
| 15 | remembers, against half and half | 5 of 40 | 13 of 39 | 12 of 37 | 13 of 33 |
| 15 | remembers, against eats both | 38 of 40 | 24 of 38 | 20 of 39 | 6 of 29 |
| 15 | remembers for a while, against half and half | 7 of 40 | 8 of 40 | 10 of 39 | 9 of 33 |
| 15 | remembers for a while, against eats both | 34 of 40 | 29 of 39 | 23 of 37 | 7 of 32 |
| 15 | remembers for a while, against remembers | 14 of 40 | 19 of 39 | 17 of 37 | 17 of 32 |

The evolved creatures had 10,000 ticks in worlds with the same size of regions, and a toxin that cost 5.

## What it shows

- **Today's neurons can hold a memory.** No new kind of neuron is needed.
- **In worlds with regions, the memory didn't beat simpler creatures.** No creature with a memory clearly beat the half-and-half group. Against creatures that eat both foods, a memory helped only with the costlier toxin and borders 50 squares apart, and it lost where borders were 13 squares apart.
- **A mild toxin hardly punishes eating everything.** A toxic bite costs 5 and a nourishing one gives 15, so creatures that eat both still gain.
- **Forgetting helped where the toxin was mild and there were regions.** It let creatures try a food again after crossing a border. With the costlier toxin it made no clear difference.
- **Evolved creatures were far behind in worlds with regions.** They lost most contests to the creature that remembers for a while. But that doesn't show that memory was the reason, since evolved creatures also move and eat less well in general.

**A likely reason that memory pays so little:** each split erases it, and creatures split after about 7 meals. Both offspring then have to be hurt again. A creature that eats only one food inherits its diet, and most of its relatives live in the region where that diet is right. This wasn't tested.

**Limits:** one way of wiring a memory, and wandering by the smell of both foods. A creature that also steered toward the food it trusts might do better.
