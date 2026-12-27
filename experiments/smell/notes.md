# Do creatures use the smell of food, and how?

40 seeds for each kind of creature in each world, evolved for 30,000 ticks. Every kind senses food on its own square, its energy, and its fatigue. They differ in what else they sense:

- **Smell:** the strength of smell on their square.
- **Directional:** food on the squares ahead, to the left, and to the right.
- **Both,** or **neither.**

The **default** world is `smell-config.json`. In the **sparse** world, each piece of food gives 30 energy instead of 10 and grows a third as fast, so there is less of it on the ground, and `half` is 1 instead of 4, which makes faint smells easier to notice.

Averages over surviving populations, for the last 5,000 ticks:

| World | Senses | Survived | Creatures | Squares with food | Gathering | Travel | Keeps going after smell got weaker, stronger |
|---|---|---|---|---|---|---|---|
| default | smell | 26 | 143 | 2,442 | 1.39 | 20.9 | 33.9%, 34.6% |
| default | directional | 29 | 180 | 2,086 | 1.25 | 17.5 | 29.0%, 32.0% |
| default | both | 28 | 149 | 2,479 | 1.31 | 16.9 | 35.2%, 37.3% |
| default | neither | 25 | 139 | 2,461 | 1.40 | 20.9 | 34.7%, 35.4% |
| sparse | smell | 40 | 272 | 839 | 1.47 | 19.2 | 38.0%, 38.7% |
| sparse | directional | 40 | 331 | 535 | 1.43 | 17.2 | 34.1%, 35.5% |
| sparse | both | 40 | 325 | 536 | 1.46 | 15.3 | 32.7%, 34.3% |
| sparse | neither | 40 | 269 | 808 | 1.49 | 18.8 | 35.8%, 36.5% |

**Gathering** is the smell where creatures are, divided by the average over the map. **Travel** is the distance in squares between a creature and its ancestor (or itself) 1,000 ticks before. The last column compares moves at the same strength of smell, on squares without food.

Competing for 5,000 ticks in a shared world, how often the first came out ahead:

| | Default | Sparse |
|---|---|---|
| Smell against the same creatures with smell cut | 12 of 26 | 21 of 40 |
| Both against the same creatures with smell cut | 9 of 28 | 25 of 40 |
| Smell against neither | 11 of 17 | 14 of 40 |
| Directional against neither | 19 of 20 | 40 of 40 |
| Smell against directional | 2 of 19 | 0 of 40 |
| Both against directional | 8 of 21 | 18 of 40 |

"Cut" means that the connections from smell are removed, and each neuron's bias is moved by what they brought on average.

- **Creatures don't use smell.** Those that have it are like those with neither sense in every measure, do no better against them, and do as well with it cut.
- **They don't climb.** They keep going slightly more often after the smell got stronger, by 0.7 to 0.8 percentage points. But so do creatures with neither sense, by 0.7, so something other than smelling causes it.
- **They don't use the level of smell either.** Creatures move less where the smell is strong, but creatures that can't smell do so just as much.
- **The directional sensors are worth a lot,** above all where food is sparse. Adding smell to them brings no clear gain.
- **Sparse food didn't help smell.** The signal is clearer there, but it still goes unused.

**What this doesn't show:** whether following smell would pay if a creature could do it, or whether these networks can do it at all.
