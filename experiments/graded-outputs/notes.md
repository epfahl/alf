# Do creatures do at least as well if neurons put out real numbers, instead of 1 or 0 at random?

**Yes.** Graded neurons did clearly better in the default world. In the sparse world they were ahead on average, but not clearly. They were not clearly worse at anything we had set a limit for, so by the rule set beforehand they replace on/off neurons.

## Setup

- **On/off neurons** put out 1 with chance `p`, or else 0. The action with the most votes is taken, and ties are broken at random.
- **Graded neurons** put out `p` itself. An action is picked by a softmax over how strongly each output neuron is driven, in which doing nothing has a score of 0. See `SPEC.md`.

40 populations of each kind evolved for 100,000 ticks from random networks with 6 hidden neurons, without learning, in two worlds:

- **Default:** the default world, where no neurons adapt.
- **Sparse:** following the smell of food pays, half of the neurons adapt, and mutation redraws connections a third as often, as in the recent experiments.

Then 100 creatures of one kind shared a world with 100 of the other kind for 5,000 ticks, without mutation. Each population met up to 10 of the other kind.

Limits, set before the run: graded neurons are clearly worse if their share of the living is below 50%, or if more of their populations die out, by more than 3 standard errors.

## Results

Standard errors in parentheses. Habits are averages over the last 10,000 ticks of evolving, over the populations that survived.

| | Default, graded | Default, on/off | Sparse, graded | Sparse, on/off |
|---|---|---|---|---|
| Share of the living in contests | **0.781 (0.064)** | 0.219 | 0.678 (0.063) | 0.322 |
| Populations that survived | 28 of 40 | 30 of 40 | 36 of 40 | 40 of 40 |
| Creatures | 167 (4) | 157 (4) | 270 (4) | 265 (3) |
| Tries to eat when on food | 89% (3) | 77% (2) | 91% (2) | 76% (3) |
| Tries to eat when off food | 0.4% (0.1) | 1.0% (0.2) | 1.0% (0.3) | 1.6% (0.7) |
| Waits | 27% (1) | 28% (1) | 20% (3) | 30% (2) |

- **Graded creatures ate more reliably.** With on/off neurons, a creature on food whose neurons for eating and moving both fire picks one at random. That is a likely reason for the difference, but it wasn't tested.
- **Extinction isn't settled.** 16 of 80 graded populations died out, against 10 of 80, all within the first 4,100 ticks. This is within chance. But the test could only have detected a difference of about 30 percentage points in the default world, and 14 in the sparse one.

## What this doesn't show

- **Which part helps.** Outputs and the way actions are chosen changed together.
- **Anything about learning.** The rule for learning needs on/off neurons, and nothing learned here.
- **Whether hidden neurons pay now** (F38).
