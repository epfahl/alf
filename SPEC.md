# Evolving creatures: build spec

## Purpose

A small artificial-life world. Simple creatures, each controlled by a small random network, live on a grid, spend and gain energy, die, and split with mutation. There is no goal, no score, and no central controller. We want to see what organized behavior emerges.

Later layers are added one at a time. The data structures must leave room for the ones listed below, but none of those should be built until we decide to.

Status: version 1 is built, and fatigue has been added to it. Numbers are still open to tuning.

## Terms

| Term | Meaning |
|---|---|
| Tick | One time step of the world |
| Energy | A creature's stored food, one number. At 0 or below it dies |
| Age | Ticks since the split that made a creature, or since the start. The older it is, the likelier it is to die |
| Fatigue | How tired a creature is, one number. Too much of it forces a rest |
| Input | A number available to the network each tick (see list below) |
| Neuron | A unit that takes in numbers and outputs 1 with some probability, otherwise 0 |
| Output neuron | A neuron labelled with one action |
| Hidden neuron | Any other neuron |
| Connection | A one-way link from an input or neuron to a neuron, with a weight |
| Weight | A real number. An absent connection acts like a weight of 0, but can't learn |
| Bias | One inherited real number per neuron, added to its total |
| Genome | Everything inherited: the neuron list, the connection list, and the biases |

Do not name neurons after behaviors. A neuron has no purpose; behavior is described only after watching creatures.

## Version 1

Language: Rust. See `ARCHITECTURE.md` for how the code is organized and how runs are viewed.

### World
- 100 x 100 grid, edges wrap around.
- Each square holds at most one food item and at most one creature.
- Each creature faces one of four directions, chosen at random at birth. Neighboring squares are the 4 that share an edge.
- Each tick, every piece of food disappears with probability 0.001 (`food_decay`). Then every square without food gains some with a small probability, 0.006 on average (`food_growth`).
- At the start, each square has food with the probability it would settle to if nobody ate: `g / (g + d - g * d)`, where `g` is its own growth rate and `d` is the decay rate. Setting `starting_food` to a number gives every square that probability instead.
- Some ground is more fertile. The logarithm of a square's growth rate is a random Gaussian field, new for each world: standard deviation 2 (`log_sd`), and correlation `exp(-r^2 / (2 * L^2))` between squares a distance `r` apart, with correlation length `L` = 12. Rates are scaled so that their average over the world is exactly 0.006. The field wraps around like the world. `"fertility": null` in the world's configuration makes growth the same everywhere.

### Ground that wears out
Eating exhausts the ground, so that a good spot can't be lived on forever. See `experiments/worn-ground`.

- Each square has a condition from 0 to 1 that multiplies its growth rate. All start at 1.
- When food is eaten, the square loses 5% of its condition (`per_meal`).
- Every tick, condition recovers towards 1, closing 63% of the gap in 3,000 ticks (`recovery_ticks`).
- `"wear": null` in the world's configuration turns this off.

### Smell
Each piece of food adds `1 / (1 + r^2)` to the smell of every square within 10 squares (`range`), where `r` is the distance the short way around the edges. That is 1 on its own square, 0.5 on the next, and 0.2 two squares away. Smell appears and disappears along with the food.

### Food patches (optional, off by default)
With `world.patches` set, a block of 10 x 10 squares (`size`) at a random place now and then fills with ordinary food, enough for many creatures. The chance is the same on every tick, and puts 25 ticks (`interval`) between patches on average. Squares that already have food stay as they are. Patches come on top of ordinary growth, and can appear on any ground, however barren or worn.

### A second food (optional, off by default)
With `world.food_b` set, there is a second kind of food, B, next to the first, A.

- Eating it changes energy by `energy`, -10 by default. Below 0 it is toxic, and can kill. Creatures aren't told.
- It grows at its own average rate (`growth`), on fertile ground of its own: a second random field like the first, drawn separately. So some places are rich in A, some in B, some in both, and some in neither.
- A square holds one piece of either kind, so food B that nobody eats takes up room.
- It decays, smells, and wears the ground like A. Both kinds share the condition of the ground.
- With `trade` set, the two kinds trade energies in half of the squares: A gives what B gives elsewhere, and B what A gives. If B is toxic elsewhere, then in these regions A is. They are where a random field like that of the fertile ground, drawn separately, is above its median. Its correlation length is 16 by default, which puts borders about 50 squares apart. By default, creatures can't sense which region they are in. The sense `ground_here` tells them: it is 1 in these regions and 0 elsewhere, and says nothing about what is good to eat.
- The inputs `food_b_here` and `smell_b` sense it. `food_here`, `smell`, and the sensors for squares nearby sense only A.

### Creatures that eat each other (optional, off by default)
With `attack` set, eating does something else where there is no food: a creature that tries to eat on a square without food attacks the creature on the square ahead of it, if there is one. There is no separate action or species. Any creature can attack any other, relatives included.

- An attack succeeds with probability `1 / (1 + exp(-(A - V - advantage) / softness))`, where `A` and `V` are the energies of the attacker and the victim, `advantage` is 50, and `softness` is 15. This is the Elo formula for the chance to win a game, with energy as the rating and a handicap for the attacker.
- If it succeeds, the victim dies. The attacker gains two thirds (`gain`) of the energy the victim had, and the rest is lost. If it fails, nothing happens to the victim.
- An attack costs 5 energy (`cost`) either way, on top of the usual 0.5 for trying to eat. It adds no extra fatigue.
- A victim that hasn't acted yet in this tick no longer does. Its square stays taken until the dead are removed.

| Attacker's energy | Victim's energy | Chance of success |
|---|---|---|
| 45 | 45 | 3% |
| 100 | 70 | 21% |
| 100 | 50 | 50% |
| 100 | 40 | 66% |

Two inputs sense other creatures. `creature_ahead` is 1 if there is one on the square ahead. `creature_smell` works like the smell of food: each creature adds `1 / (1 + r^2)`, a creature doesn't smell itself, and the smell sensed as 0.5 is 1 (`creature_half`). Neither says who is a relative or how much energy another creature has.

### Signals (optional, off by default)
By default every creature smells all the time. With `signal` set, a creature smells only when it chooses to.

- An output neuron labelled `signal` belongs to a group of actions of its own (see Choosing an action). On each tick in which it wins, the creature gives off its smell for that tick, from the square it ends up on. Otherwise it has none, and can't be smelled.
- Others sense it on the next tick through `creature_smell`. It says nothing about who sent it or why. Whatever it comes to mean depends on when creatures signal.
- Each tick of signaling costs 0.1 energy (`cost`) and no fatigue (`fatigue`), on top of the other action. If `fatigue` is above 0, a creature too tired for it doesn't signal.
- New creatures start out silent, so the signal of a creature that splits or dies ends in that tick.
- Starting networks need the output `signal` and the input `creature_smell`, which aren't among the defaults.

### Inputs (4)
1. Food on this square (0 or 1)
2. Own energy / 100 (usually between 0 and 1, but not capped)
3. Own fatigue / 10 (0 when fresh, 1 at the limit; see Fatigue)
4. Smell on this square, as `smell / (smell + half)`. `half` is 4: the smell that is sensed as 0.5. This keeps the input between 0 and 1 however much food there is. It gives no direction.

Sensors for food ahead, to the left, and to the right (0 or 1) can still be chosen in the configuration. They were part of the default until smell replaced them.

### Network
- 10 neurons to start: 6 hidden and 4 output (turn left, turn right, move forward, eat).
- Any neuron may receive any input and any neuron's output from the previous tick, including its own. At birth, all previous outputs are 0.
- Each neuron outputs `p = 1 / (1 + exp(-4 * (total + b)))`, a number between 0 and 1. `total` is the sum of weight x incoming number, and `b` is the bias. The 4 is `network.steepness`.
- With `network.activation` set to `relu` (off by default), each neuron outputs `max(0, total + b)` instead, but at most 10 (`network.relu_cap`), so that a loop of connections can't grow without end. This changes only what neurons pass on to each other. How likely an action is still follows from `total + b` (see "Choosing an action").
- Neurons aren't random. The randomness is in choosing an action, and it is how creatures explore.
- Until 2026-12-30, a neuron output 1 with probability `p`, or else 0, and the action with the most votes was taken. The findings up to F45 come from such neurons, and F46 to F50 compare the two.

### Neurons that adapt (optional)
Off by default. Each neuron has a rate from 0 to 1 and keeps a running average of its total, which starts at 0 at birth. Its output depends on `total - average + b`, and then the average moves toward the total by the rate: `average = rate * total + (1 - rate) * average`. So it gets used to what is steady and responds to change. At a rate of 0 it is an ordinary neuron.

- `network.adapting` is the chance that a neuron adapts when its rate is drawn. Otherwise its rate is 0.
- Rates are drawn between `network.slowest_rate` (0.02) and 1, evenly on a log scale. They are inherited, and at each split each has a 2% chance (`mutation.rate_redraw`) of being redrawn.

### Weights
Starting weights and biases are drawn from a normal distribution with standard deviation 0.5 (`network.weight_sd` and `network.bias_sd`), so that random creatures try a mix of actions (F50). A connection that a mutation adds later is drawn with a standard deviation of 1. Weights have no limits. At each split, every weight gains Gaussian noise with standard deviation 0.1 (`mutation.weight_sd`). (At first, each weight was -1 or +1. The findings up to F24 come from such networks.)

### Learning (optional)
Off by default. With `learning` set, weights change during life. A connection leads from a sender (an input or a neuron) to a receiver (a neuron). Each connection to an output neuron keeps a **trace**: whether the neuron's action was recently picked more or less often than expected while the sender was sending a signal. It is 0 at birth. Every tick, after costs are charged and before splits:

1. `trace = keep * trace + (picked - chance) * signal`
2. `weight = weight + rate * energy change * trace`

- `signal` is what the sender sent, `picked` is 1 if the neuron's action was picked and 0 if not, and `chance` is the chance it had (see "Choosing an action"). For a receiver that adapts, `signal` is the difference from what it is used to, averaged at the neuron's own rate, because that is what its output depends on.
- Hidden neurons take no action, so they don't learn. Only evolution changes the connections that lead to them.
- `energy change` covers this tick only. It is `ln(energy after / energy before)`, so that a meal means more to a hungry creature. The halving at a split doesn't count.
- `keep` is 0.95 and `rate` is 1, which worked well in `experiments/learning-lab`.
- Biases learn by the same rule. Their rate is the learning rate times `bias_share` (0.01 by default, because at the same rate as weights they ruin the network). At 0 they don't learn. A bias acts as the weight of a connection that always carries a signal of 1, so its trace is `keep * trace + (picked - chance)`. That holds for adapting neurons too, because they never get used to their bias.
- The rate belongs to each creature, and offspring inherit it. At 0 a creature doesn't learn. It mutates only if `mutation.learning_rate_sd` is above 0, and can't go below 0.
- Offspring start with the weights and biases their parent was born with, or with the learned ones if `pass_on` is on. Traces always restart at 0.

Example, for the creature in "Choosing an action" that eats 67% of the time: it eats on food, and its energy goes from 50 to 64, a change of 0.25. At a rate of 1, a connection from "food here" to eating changes by 0.25 x (1 - 0.67) = +0.08, and one to moving by 0.25 x (0 - 0.24) = -0.06.

### Timing
- Input to neuron: no delay. Neurons use the current tick's inputs.
- Neuron to neuron, including a neuron to itself: exactly one tick.
- Output neuron to action: no delay. The action happens in the same tick.
- So a direct input-to-output connection can act in the same tick, and each extra neuron along the path adds one tick. Reaction time is never set directly; it follows from the wiring.
- A chain of neurons can carry a signal for as many ticks as it has links. A loop of connections is the only way a network can hold information indefinitely.

### Choosing an action
Actions come in groups. Those in one group exclude each other, and those in different groups can happen in the same tick: a creature can move and signal, but not move and turn. Turning, moving, eating, and waiting form one group (the body). Signaling is a group of its own (the voice).

A group picks one action by a softmax:

- An action's score is `total + b` of its output neuron, or the sum if it has several. An adapting neuron counts `total - average + b`. Doing nothing has a score of 0, plus that of any neuron for waiting.
- Each option is picked with a chance in proportion to `exp(4 * score)`, with the same 4 as above.
- Example: eating scores 0.5 and moving 0.25. The three options weigh `exp(2)` = 7.4, `exp(1)` = 2.7, and 1 for doing nothing. So the creature eats 67% of the time, moves 24%, and waits 9%.
- Signaling is alone in its group, so its chance is `p`, the output of a sigmoid neuron.
- An output neuron passes on its output like any other, not whether its action was taken.
- Several output neurons may share a label. This is deliberate: it allows redundancy.

### Order of events in a tick
1. All creatures read their inputs from the same world state.
2. All networks update.
3. Actions are carried out in random order. Moving into an occupied square fails but still costs energy and adds fatigue. An action the creature is too tired for isn't tried.
4. Costs are charged, fatigue rises for those that acted and falls for those that waited, and dead creatures are removed.
5. In random order, each creature with a free neighboring square may split (see Splitting).
6. Worn ground recovers a little, food decays, food grows, and a patch of food may appear.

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

### Fatigue
Energy is how much a creature has. Fatigue limits how fast it can use it.

- Each creature has fatigue from 0 (fresh) to 10. Starting creatures have none.
- An action adds as much fatigue as it costs in energy. If that would take fatigue above 10, the action fails and the creature waits instead, paying only the cost of the tick.
- A tick spent waiting by choice lowers fatigue by 2. A tick of forced rest, when the creature was too tired for the action it chose, lowers it by only 1, so running out is worse than stopping early.
- After a split, both creatures have the fatigue their parent had.
- `"fatigue": null` in the configuration turns the limit off.

The limit makes creatures rest more and spend less energy, and most populations evolve to move less when tired. See `fatigue-limit`, `hand-wired-pacing`, and `evolved-pacing` in `experiments/`.

### Splitting
- Each tick, a creature with energy `E` and a free neighboring square splits with probability `p`: 0 at `E` = 80 or below, rising in a straight line to 1 at `E` = 120 or above. In between, `p = (E - 80) / 40`.
- The split costs 10 energy, and each of the two creatures gets half of the rest: `(E - 10) / 2`. Since `E` is above 80, each gets more than 35.
- One of the two creatures takes the original square; the other takes a free neighboring square chosen at random.

### Old age
A creature can also die of age, so that one with plenty of food but no room to split doesn't live forever. See `experiments/old-age`.

- Lifetimes follow a Weibull distribution: a creature that never starves or splits lives to at least age `a` with probability `exp(-(a / scale)^shape)`. `scale` is 1,000 ticks and `shape` is 3, so 12% would die by age 500, 63% by 1,000, and 97% by 1,500. At `shape` 1, the chance of dying would be the same at every age.
- Age counts from the split that made the creature, so both successors start at 0.
- One pair of settings applies to every creature. Creatures don't sense their age, and it isn't inherited.
- The energy a creature held when it died is lost.
- `"lifespan": null` in the configuration turns old age off.

### Mutation, at each split, separately for each of the two creatures
- Each possible connection has a 1% chance of being redrawn by the same rule used at the start (absent with high probability, otherwise a new random weight). Drawing them present and absent more evenly would push networks toward being two-thirds connected, which removes most differences in path length.
- Every weight and every bias gains its own Gaussian noise with standard deviation 0.1.

### Not in version 1
Learning during life. By default, weights and biases are still fixed from birth to death.

## Room for later layers

| Later layer | What version 1 must do now |
|---|---|
| Adding and removing neurons, inputs, and outputs | Store the genome as lists with stable ids, not a fixed-size matrix |
| Redundancy | Allow several inputs of the same kind and several output neurons with the same label |
| Sensing other creatures | Keep inputs in a table of functions from (world, creature) to a number |
| Signaling (built) | Let a square hold extra values besides food; keep actions in a table |
| Richer energy: cost per neuron and connection, food left by the dead, transfers between creatures | Route every energy change through one function that records its cause |
| Different foods, and foods that change value | Give each food item a kind |
| Learning during life | Store each weight twice: at birth and now. In version 1 they are always equal |
| Inheriting learned weights | Same as above |

## What to record
- Per tick: number of creatures, amount of food of each kind, births, splits, deaths, total energy by cause, and actions that failed because the creature was too tired. A split ends one creature and starts two; it counts as two births and no death.
- Per creature: parent, birth tick, the tick it ended and whether it starved, died of age, was eaten, or split, genome.
- Action counts, split by what the creature sensed: how often creatures eat with and without food on their square, and how often they move forward with and without food ahead. Signals are counted along with them. They come on top of another action, so they don't add to the total.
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
2. Foods that change value
3. Learning during life
4. Signaling (built)

Adding and removing neurons is now backlog #17.

## Open decisions
- Whether biases should later be learned as well as inherited.
