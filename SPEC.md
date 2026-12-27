# Evolving creatures: build spec

## Purpose

A small artificial-life world. Simple creatures, each controlled by a small random network, live on a grid, spend and gain energy, die, and split with mutation. There is no goal, no score, and no central controller. We want to see what organized behavior emerges.

Build version 1 only. The data structures must leave room for the later layers listed below, but none of those layers should be built yet.

Status: version 1 is built. Numbers are still open to tuning.

## Terms

| Term | Meaning |
|---|---|
| Tick | One time step of the world |
| Energy | A creature's stored food, one number. At 0 or below it dies |
| Input | A number available to the network each tick (see list below) |
| Neuron | A unit that takes in numbers and outputs 1 with some probability, otherwise 0 |
| Output neuron | A neuron labelled with one action |
| Hidden neuron | Any other neuron |
| Connection | A one-way link from an input or neuron to a neuron, with a weight |
| Weight | +1 or -1. No connection is the same as weight 0 |
| Bias | One inherited real number per neuron, added to its total |
| Genome | Everything inherited: the neuron list, the connection list, and the biases |

Do not name neurons after behaviors. A neuron has no purpose; behavior is described only after watching creatures.

## Version 1

Language: Rust. See `ARCHITECTURE.md` for how the code is organized and how runs are viewed.

### World
- 100 x 100 grid, edges wrap around.
- Each square holds at most one food item and at most one creature.
- Each creature faces one of four directions, chosen at random at birth. Neighboring squares are the 4 that share an edge.
- At the start, each square has food with probability 0.6, as if food had already been growing for about 450 ticks. This matters: random creatures are poor at finding food, and with probability 0.05 every population starved within a few hundred ticks.
- Each tick, every square without food gains food with probability 0.002.
- Start: 200 creatures with random genomes, 50 energy each. Each possible connection exists with probability 3 / (number of possible senders), so a neuron starts with about 3 incoming connections; its weight is +1 or -1 with equal chance. Biases are Gaussian, mean 0, standard deviation 1.

### Inputs (5)
1. Food on this square (0 or 1)
2. Food on the square ahead (0 or 1)
3. Food on the square to the left (0 or 1)
4. Food on the square to the right (0 or 1)
5. Own energy / 100 (usually between 0 and 1, but not capped)

### Network
- 10 neurons to start: 6 hidden and 4 output (turn left, turn right, move forward, eat).
- Any neuron may receive any input and any neuron's output from the previous tick, including its own. At birth, all previous outputs are 0.
- Each neuron outputs 1 with probability `p = 1 / (1 + exp(-4 * (total + b)))`, where `total` is the sum of weight x incoming number and `b` is the bias.
- The randomness is how creatures explore.

### Timing
- Input to neuron: no delay. Neurons use the current tick's inputs.
- Neuron to neuron, including a neuron to itself: exactly one tick.
- Output neuron to action: no delay. The action happens in the same tick.
- So a direct input-to-output connection can act in the same tick, and each extra neuron along the path adds one tick. Reaction time is never set directly; it follows from the wiring.
- A chain of neurons can carry a signal for as many ticks as it has links. A loop of connections is the only way a network can hold information indefinitely.

### Choosing an action
- For each action, count how many of its output neurons output 1.
- The action with the highest count is taken. Ties are broken at random. If all counts are 0, the creature waits.
- Several output neurons may share a label. This is deliberate: it allows redundancy.

### Order of events in a tick
1. All creatures read their inputs from the same world state.
2. All networks update.
3. Actions are carried out in random order. Moving into an occupied square fails but still costs energy.
4. Costs are charged and dead creatures removed.
5. In random order, each creature with a free neighboring square may split (see Splitting).
6. Food grows.

### Energy
| Event | Change |
|---|---|
| Each tick, whatever the action | -0.5 |
| Waiting | 0 |
| Turning left or right | -0.5 |
| Trying to eat, whether or not food is there | -0.5 |
| Trying to move forward, whether or not the square is free | -1 |
| Eating food | +10 |
| Splitting | -10 |

Action costs are added to the cost of the tick. There is no upper limit on energy.

### Splitting
- Each tick, a creature with energy `E` and a free neighboring square splits with probability `p`: 0 at `E` = 80 or below, rising in a straight line to 1 at `E` = 120 or above. In between, `p = (E - 80) / 40`.
- The split costs 10 energy, and each of the two creatures gets half of the rest: `(E - 10) / 2`. Since `E` is above 80, each gets more than 35.
- One of the two creatures takes the original square; the other takes a free neighboring square chosen at random.

### Mutation, at each split, separately for each of the two creatures
- Each possible connection has a 1% chance of being redrawn by the same rule used at the start (absent with high probability, otherwise +1 or -1). Drawing -1, 0, +1 with equal chance would push networks toward being two-thirds connected, which removes most differences in path length.
- Each bias gains Gaussian noise with standard deviation 0.1.

### Not in version 1
No learning during life. Weights and biases are fixed from birth to death.

## Optional: stamina

A limit on how long a creature can keep acting, separate from energy. It is off by default; `"stamina": {}` in the configuration turns it on.

- Each creature has stamina from 0 to 10. Starting creatures begin full.
- An action uses as much stamina as it costs in energy. Without enough, the action fails and the creature waits instead, paying only the cost of the tick.
- A tick spent waiting by choice regains 2. A tick of forced rest, when the creature was too tired for the action it chose, regains only 1, so running out is worse than stopping early.
- After a split, both creatures have the stamina their parent had.
- Fatigue, `1 - stamina / 10`, is available as an input: 0 when fresh, 1 when stamina is used up. It isn't among the default inputs, so add `"fatigue"` to `network.inputs` to use it.

**Sensing stamina directly.** The input was first stamina / 10 instead of fatigue. Over 40 seeds and 20,000 ticks, the limit makes creatures rest more and spend less, but being able to sense stamina has given no clear advantage, in shared worlds against creatures that can't sense it:

| Regained per forced rest | Sensing creatures ahead | Populations that survived, not sensing / sensing |
|---|---|---|
| 2 (same as chosen rest) | 18 of 39 | 39 / 40 |
| 1 (now the default) | 15 of 37 | 38 / 39 |
| 0.25 | too few survivors to compare | 11 / 17 |

Sensing stamina can pay, but evolution didn't find the wiring in that time. Evolved creatures were given a +1 connection from stamina to "move forward" by hand and put in a world with unmodified copies of themselves, without mutation (75 populations, 5,000 ticks):

| Change to "move forward" | Ahead of their copies |
|---|---|
| Connection alone | 22 of 75 |
| Connection, and bias lowered by 0.2 | 39 of 75 |
| Connection, and bias lowered by 0.5 | 54 of 75 |
| Connection, and bias lowered by 0.8 | 58 of 75 |
| Bias lowered by 0.35, no connection | 25 of 75 |

Each step hurts by itself; only both together help. The connection alone makes creatures move more at every stamina level, because the input is never negative.

**Sensing fatigue.** With this input, a single -1 connection to "move forward" holds a creature back as it tires and has no effect when it is fresh. Creatures evolved normally with it, over 60 seeds, 58 of which survived:

| Ticks | Populations where most creatures have fatigue to "move forward" at -1 | At +1 | Ahead of creatures without the input |
|---|---|---|---|
| 20,000 | 13 of 58 | 0 | 28 of 53 |
| 50,000 | 24 of 58 | 0 | 29 of 53 |
| 100,000 | 41 of 58 | 0 | 36 of 53 |

So evolution does find pacing, but slowly. The stamina input wasn't run for 100,000 ticks, so how much faster fatigue is hasn't been measured.

## Room for later layers

| Later layer | What version 1 must do now |
|---|---|
| Adding and removing neurons, inputs, and outputs | Store the genome as lists with stable ids, not a fixed-size matrix |
| Redundancy | Allow several inputs of the same kind and several output neurons with the same label |
| Sensing other creatures | Keep inputs in a table of functions from (world, creature) to a number |
| Signaling | Let a square hold extra values besides food; keep actions in a table |
| Richer energy: cost per neuron and connection, food left by the dead, transfers between creatures | Route every energy change through one function that records its cause |
| Different foods, and foods that change value | Give each food item a kind |
| Learning during life | Store each weight twice: at birth and now. In version 1 they are always equal |
| Inheriting learned weights | Same as above |
| Richer neuron types | Give each neuron a kind; version 1 has one |

## What to record
- Per tick: number of creatures, amount of food, births, splits, deaths, total energy by cause, and actions that failed for lack of stamina. A split ends one creature and starts two; it counts as two births and no death.
- Per creature: parent, birth tick, the tick it ended and whether it starved or split, genome.
- Action counts, split by what the creature sensed: how often creatures eat with and without food on their square, and how often they move forward with and without food ahead.
- For a sample of creatures every so often: the shortest path from each input to each action, and the number of neurons and connections.
- A random seed for each run, so that any run can be repeated exactly. All randomness, including random orderings, comes from this seed. Never loop over a standard Rust `HashMap` or `HashSet`, whose order varies between runs; use ordered collections.

## Checks
1. The same seed gives the same run.
2. Energy adds up: every change in total creature energy is explained by a recorded cause, including the 10 charged at each split.
3. A creature with no connections and very negative biases waits until it starves, on schedule: 100 ticks from 50 energy.

## Questions version 1 should answer
1. Does the population persist across many seeds without constant tuning? Measure this by time to extinction, including the tick by which half the populations have died out, not only by whether they last to a chosen tick.
2. After many generations, do creatures placed in a fresh copy of the world live longer than random creatures placed in the same world?
3. What do they do? Describe this from watching and from measured action counts.
4. Do actions become more closely tied to inputs over generations? For example, does eating become more likely with food present than without it?

If the answer to 1 or 2 is no, fix that before adding any layer.

## Order for later layers (a suggestion)
1. Sensing other creatures
2. Adding and removing neurons, with an energy cost for each
3. Foods that change value
4. Learning during life
5. Signaling

## Open decisions
- Whether biases should later be learned as well as inherited.
