# What helps evolution find how to follow a smell?

40 seeds per setting in the sparse world of `experiments/smell`, evolved for 30,000 ticks, and some for 150,000. Each setting changes one or two things:

- **5 times the redraws:** each possible connection has a 5% chance of being redrawn at a split, not 1%.
- **Large mutations:** 5% of offspring redraw 20% of their connections, and their biases change 5 times as much.
- **18 hidden neurons,** not 6.
- **Senses wired in:** every input connects to every hidden neuron, with random signs.
- **Adapting:** half of all neurons adapt when their rate is drawn.

Three measures:

- **Against cut:** how often creatures beat copies of themselves that can't notice smell. Half the time means that they don't use it.
- **Toward and away:** the share of creatures with wiring that follows smell, and with its mirror image, which leads away. Without selection the two are equally common. For the adapting settings this is one connection from smell to an adapting neuron, otherwise a comparison with a memory neuron.
- **Against today's:** how often they beat creatures with today's settings, evolved for as long.

| Setting | Ticks | Against cut | Toward, away | Against today's |
|---|---|---|---|---|
| today's | 30,000 | 22 of 40 | 4%, 3% | |
| 5 times the redraws | 30,000 | 21 | 3%, 3% | 7 of 40 |
| large mutations | 30,000 | 23 | 6%, 3% | 23 |
| 18 hidden neurons | 30,000 | 20 | 1%, 1% | 19 |
| senses wired in | 30,000 | 18 | 19%, 6% | 22 |
| adapting | 30,000 | 23 | 26%, 8% | 25 |
| adapting, senses wired in | 30,000 | 22 | 28%, 11% | 23 |
| adapting, large mutations | 30,000 | 30 | 27%, 8% | 18 |
| today's | 150,000 | 24 | 6%, 2% | |
| large mutations | 150,000 | 18 | 5%, 3% | 15 |
| senses wired in | 150,000 | 17 | 20%, 15% | 21 |
| adapting | 150,000 | 26 | 30%, 9% | 21 |

- **Adapting is the only change that led creatures to use smell, and only a little.** Wiring that follows smell was about three times as common as its mirror image (17 to 22 percentage points apart, standard error 4 to 5). Over the four adapting settings, creatures beat their cut copies in 101 of 160 worlds. Over the other eight it was 163 of 320.
- **It didn't make them better competitors:** ahead of today's creatures in 87 of 160.
- **More mutation hurt.** With 5 times the redraws, creatures lost to today's in most worlds.
- **Larger mutations, more neurons, and 5 times as long made no clear difference.**
- **Senses wired in** favored the memory wiring at 30,000 ticks (19% against 6%), but not clearly at 150,000, and cutting smell did no harm.

**Limits:** when smell is cut, the biases are corrected for an average reading of 0.6, the same for every population. This was tested only where food is sparse.
