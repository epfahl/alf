# Do learned weights help by their direction, or only by adding variation?

When learned weights are handed down, creatures also come to differ more, which gives selection more to work with. The controls keep the size of each weight change but reverse some at random:

- **Random each tick:** each change to each connection is reversed with a chance of 1 in 2.
- **Random each life:** at birth, each connection has a chance of 1 in 2 that all its changes are reversed for life.

The world and networks are those of `learning-spreads`: sparse food, a third of the usual mutation, half of the neurons adapting. Offspring always get the changed weights. In contests between random networks nothing learns or mutates, so only the inherited weights count. "Ahead" means that more than half of the creatures alive after 5,000 ticks descend from that side. Of 40, chance alone often gives anything from 14 to 26.

## Simple creatures with only smell to learn, against the same without learning

This repeats a test of `learning-world`.

| Changes | Rate 1 | Rate 3 |
|---|---|---|
| learned | 37 | 38 |
| random each tick | 35 | 37 |
| random each life | 38 | 34 |

## Random networks

How often learned was ahead of the controls at 3,000, 10,000, and 30,000 ticks:

| Setting | Against random each tick | Against random each life |
|---|---|---|
| rate 0.3 | 23, 25, 23 | 28, 28, 27 |
| rate 1 | 25, 25, 22 | 25, 24, 28 |
| full wiring, rate 0.3 | 36, 34, 28 | 29, 27, 27 |

How often each was ahead of populations without learning, at the same ticks:

| Setting | Learned | Random each tick | Random each life |
|---|---|---|---|
| rate 0.3 | 33, 33, 31 | 34, 28, 25 | 24, 26, 25 |
| rate 1 | 34, 34, 32 | 34, 30, 30 | 25, 25, 20 |
| full wiring, rate 0.3 | 37, 38, 37 | 24, 24, 26 | 29, 30, 26 |

Weights of -1 and 1 against real weights, both without learning: ahead in 15, 13, 11.

Weights had moved since birth by 0.04 to 0.16 (root mean square over the connections of living creatures) with learning, and by somewhat more in the controls: up to 1.6 times for random each tick, and up to 1.3 times for random each life. Mutation moves a weight by 0.033 per split.

## What it shows

- **Variation explains much of the gain.** Changes in random directions help too, though less reliably.
- **Direction adds something.** Learned was ahead in all 18 comparisons. Most are within chance taken singly, and samples of the same populations at different ticks aren't independent. It is clearest with full wiring.
- **The smell result of `learning-world` doesn't show learning.** Random changes do about as well against creatures that can't change at all.
- **Real weights are better than -1 and 1,** by the end.

**Limits:** the controls moved weights further than learning did, so sizes aren't matched exactly. Whether more mutation of weights would do as well as learning wasn't tested. Mutation here moves weights several times less than learning does.
