# Can today's neurons follow a smell if they are wired for it, and does that pay?

Every creature here is wired by hand and never mutates. All eat when there is food under them, and otherwise wander: a neuron for "move forward" and one for "turn left" fire at random. The designs differ in what steers the wandering:

- **Neither:** nothing. This is the opponent for all of them.
- **Directional:** food ahead makes it move, food to the left or right makes it turn that way.
- **Level:** moves less where the smell is strong. The number is how many times smell counts.
- **Climb:** compares the smell now with the smell a tick ago. A hidden neuron with bias -0.5 and weight +1 from smell fires about as often as the smell is strong, and is heard one tick later, so it carries a rough memory of the last smell. "Move forward" gets +1 from smell and -1 from the memory, and "turn left" the opposite. So the creature moves on when the smell got stronger, and turns when it got weaker. The number is how many times this is repeated, each with its own hidden neuron.

For each design, the two biases that set the wandering were chosen first, from 12 pairs, in separate worlds. Then 100 creatures of that design met 100 of the best "neither" in 40 shared worlds for 5,000 ticks. The two worlds are those of `experiments/smell`.

| Design | Default world: ahead in, mean share | Sparse world: ahead in, mean share |
|---|---|---|
| neither (control) | 25 of 40, 0.59 | 16 of 40, 0.44 |
| directional | 40, 1.00 | 40, 1.00 |
| level, 1 | 13, 0.40 | 14, 0.41 |
| level, 4 | 8, 0.26 | 0, 0.03 |
| **climb, 1** | **37, 0.79** | **38, 0.91** |
| **climb, 4** | **40, 0.98** | **40, 1.00** |
| climb, 16 | 2, 0.07 | 40, 0.96 |

- **Following smell pays, and today's neurons can do it.** One hidden neuron and five connections are enough to win nearly every world. Four copies win all of them.
- **More isn't always better.** Sixteen copies lose badly in the default world, at least with the biases tried.
- **Slowing down where the smell is strong doesn't pay.** It does worse the more strongly it is wired.
- **So evolution isn't finding a wiring that exists** (F18). Memory isn't what is missing.

**Limits:** the opponent is a simple hand-wired wanderer, not an evolved creature. Climbing and the directional sensors did not meet each other.
