# How do the populations compare against the same opponents?

`keeping-smell` (F24) and `learning-spreads` (F27) used different hand-wired smell followers, so their numbers can't be compared. Here every kind of population meets the same three, in the sparse world, without learning or mutation in the contests:

- **Careful follower:** the one of `keeping-smell`. It tries to eat 2% of the time when there is no food. Weights of 1 and -1 from smell.
- **Follower:** the one of `learning-world` and later. It tries to eat 12% of the time when there is no food. The same weights from smell.
- **Strong follower:** the same, with weights of 4 and -4 from smell.

Against each other, the careful one beat the follower in 40 of 40 and the strong one in 35. The strong one beat the follower in 40.

How often samples came out ahead, of 40, at 10,000 and 30,000 ticks. All had a third of the usual mutation.

| Population | Follower | Strong follower | Careful follower |
|---|---|---|---|
| weights of -1 and 1, none adapting | 4, 18 | 0, 6 | 0, 2 |
| weights of -1 and 1, half adapting | 2, 12 | 1, 10 | 0, 2 |
| real weights, none adapting | 5, 21 | 3, 7 | 1, 2 |
| real weights, half adapting | 7, 28 | 2, 16 | 1, 5 |
| the same, learning at 1 | 26, 38 | 14, 35 | 7, 30 |
| full wiring, learning at 0.3 | 32, 40 | 27, 38 | 19, 36 |

- **Evolution without learning still doesn't reach the best hand-wired creature.** The apparent improvement since F24 came from the weaker opponent.
- **Populations that learned and passed it on do reach it, and pass it.** This is the first time creatures that began at random have beaten it.
- **Real weights and adapting neurons help together,** more than either alone. The difference is modest.
- **Not wasting energy on eating matters more than following smell strongly.** The careful follower beats the strong one.

**Limits:** the controls with random directions weren't included, so this doesn't show how much of the gain is learning and how much is variation. See `learning-direction`.
