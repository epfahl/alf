# Does learning pay in a normal world?

The sparse world, with starving, splitting, and old age, but no mutation. The creature is the one of `learning-lab`: two neurons for eating, and one each for moving and turning, which adapt. The weights to be learned start at 0.

## Learners against the same creatures without learning

100 of each share a world for 5,000 ticks. How often the learners came out ahead, of 40 worlds. At a rate of 0 (control) it was 19 and 18.

When only smell is left to learn:

| Offspring start with | Energy change | Rate 0.3 | Rate 1 | Rate 3 | Rate 10 |
|---|---|---|---|---|---|
| birth weights | per food | 16 | 17 | 6 | 0 |
| birth weights | relative | 22 | 14 | 9 | 1 |
| learned weights | per food | 37 | 39 | 40 | 39 |
| learned weights | relative | 35 | 37 | 38 | 37 |

When both eating and smell are left to learn, learners won all 40 in every case, with birth weights as well as learned ones.

"Per food" divides the energy change by the energy in a piece of food. "Relative" is `ln(energy after / energy before)`.

## Populations of learners

Populations started with both to learn, passed on what they learned, and lived by themselves. Then samples with learning turned off met hand-wired smell followers, whose weights from smell are 1, or 4 for the strong ones. How often the samples came out ahead, of 40:

| Energy change, rate | Against the follower at tick 3,000, 10,000, 30,000 | Against the strong follower | Weight toward smell at 30,000 |
|---|---|---|---|
| per food, 0.3 | 23, 34, 39 | 0, 12, 32 | 3.2 |
| per food, 1 | 38, 40, 39 | 14, 21, 31 | 4.8 |
| per food, 3 | 37, 40, 39 | 33, 28, 21 | 6.7 |
| relative, 0.3 | 2, 35, 39 | 0, 1, 15 | 2.5 |
| relative, 1 | 38, 40, 40 | 0, 23, 28 | 4.2 |
| relative, 3 | 39, 39, 40 | 24, 32, 31 | 6.0 |

Populations that started as strong followers and learned in the same way never fell behind the originals: 19 to 33 of 40 at every sample.

- **Eating can be learned within one life.** The reward is immediate, so birth weights are enough.
- **Smell can't.** If offspring go back to birth weights, learning gives nothing at low rates and does harm at high ones, where chance changes the weights a lot in a short life.
- **Passing on learned weights makes smell pay,** at every rate tried.
**Corrections:** `learning-direction` showed that random changes of the same size win the smell test above about as often as learned ones, so it doesn't show that smell was learned. And the smell followers here are weaker than the one in F24 (see `same-opponents`), so the comparison with F24 below isn't valid.

- **Learning finds what evolution didn't.** Evolved creatures almost never beat a similar smell follower after 30,000 ticks (F24). Learners did so in most worlds after 3,000, and later beat even the strong one.
- **Learning doesn't wear good networks down,** as mutation does (F24).
- **The two ways to measure the energy change do about equally well.** The relative one acts like a rate about three times lower.
- **Weights didn't run away** over 30,000 ticks. Their growth slowed, reaching 2 to 7.

**Limits:** when learned weights are passed on, creatures come to differ, so selection can work on what they learned as well. This doesn't separate the two. The network was laid out by hand, with only the neurons and connections it needs, so learning had only to set the weights. Random networks are the next test.
