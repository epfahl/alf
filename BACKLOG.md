# Backlog

Ideas and questions to come back to. Nothing here is decided or scheduled. The later layers in `SPEC.md` are a separate list.

Rules for this file:

- **Append only.** New entries go at the end with the next number. Entries are never removed, reordered, or renumbered, so that a number always means the same entry.
- **Refer to entries by number,** here and in code, notes, and commits: "backlog #4".
- **Each entry has a status and dates.** The status is `open`, `done`, or `dropped`. When one is done or dropped, add a line saying what came of it and where to look.
- **Entries can be revised.** Update the text in place and set the revised date. If an idea turns into a different one, add a new entry and link the two.

## 1. Move decisions from rules into wiring

Status: open | Created: 2026-12-27

Could energy and fatigue be handled purely by wiring, with no logical checks in the code, leaving evolution to find how to use them? For example, splitting could be an action that a creature chooses, instead of something the world triggers by chance above an energy level.

The open question is where evolutionary pressure would come from without a logical condition. One way to divide it:

- **Rules set consequences**, like physics: an action costs energy, and it fails if the creature can't pay. These can't be wiring, because a creature could evolve to ignore them.
- **Wiring sets decisions**: when to rest, eat, or split.

By that division, splitting is a rule that makes a decision, so it is the first candidate to move. As an action, it would keep its cost and fail without enough energy or a free square. Creatures that split too early would leave weak successors, and ones that never split would leave none, so there is pressure on the timing without a threshold.

## 2. Speeds

Status: open | Created: 2026-12-27

Let creatures move at different speeds, such as walking and sprinting. As in many video games, creatures would recover from fatigue at the slower speed as well as at rest, and only the faster one would add to it.

## 3. Several output neurons per action

Status: open | Created: 2026-12-27

Three output neurons per action tied eating more closely to food, but those creatures lost to the one-neuron design. The reason isn't known. The test ran for only 20,000 ticks, which may be too short, so a longer one could be worthwhile. See `experiments/output-neurons/notes.md`.

## 4. Food replenishment

Status: open | Created: 2026-12-27 | Revised: 2026-12-27

Change how food comes back. By default, each square without food grows some with a small chance per tick, 0.006 on average, higher on fertile ground, and food decays.

- **A lower rate everywhere:** tested. It only makes the population smaller, not life harder (F10).
- **A rate for each square:** built, as a random Gaussian field, and part of the default world (`world.fertility`). Strong variation, now the default, makes creatures camp on the best ground; mild variation changes little by itself (F11).
- **Decay:** built (`world.food_decay`). Without it, any ground nobody visits fills up in the end, however barren. With it, each square settles at a level set by its fertility, and worlds start at that level.
- **Growth from neighbors:** not tried. The chance rises with the number of neighboring squares that have food. Food then forms patches, and an area can be eaten bare, so camping wouldn't pay for long. It needs a small base chance everywhere, or food could disappear for good.
- **Ground that wears out:** built, and part of the default world (`world.wear`). Each piece of food eaten lowers that square's fertility, which recovers slowly, over a lifespan or longer. Rich ground then can't be camped on for good, and creatures must move on or starve. Nobody is told to migrate; the pressure comes from what they do to the ground themselves. Tested: it ends camping, and families drift much farther, but don't yet head for better ground (F17).
- **Rates that change over time,** like seasons, or fertile regions that drift: not tried.
- **Costlier living or less energy per food:** not tried. By F10, this is more likely to demand skill than a lower rate is.

## 5. Smelling food from a distance

Status: open | Created: 2026-12-27 | Revised: 2026-12-27

Replace the sensors for food ahead, left, and right with one number: how strongly food smells on the creature's own square. A creature must find its way by moving and noticing whether the smell gets stronger. Bacteria do this: they keep going while things improve and turn when they don't. "Food here" stays, since it tells a creature when to eat. Comes after #4, because smell matters most when food is sparse or patchy.

**Built** as the sense `smell`, which replaced the directional sensors in the default creature. Evolved creatures don't make use of it yet (F18), although wiring made by hand from today's neurons follows it and wins (F20). So the first way below works, and the open question is why evolution doesn't find it (#21). Food farther than 10 squares doesn't count, since it adds a nearly even background.

- **Strength.** Each piece of food adds `1/r^2` to the smell at distance `r`, with some fixed amount at `r` = 0. The first idea was `1/r`, but it fades so slowly that distant food drowns out nearby food. With food on half the squares of a 100 x 100 world, all of it adds up to about 170 under `1/r` and about 14 under `1/r^2`, while one piece on the next square adds 1 under either. With food on 5% of squares, the totals are about 17 and 1.4.
- **Saturation.** The input should level off, for example `smell / (smell + half)`, where `half` is the smell that gives an input of 0.5. Inside a large cluster the smell is then strong and nearly even, which gives little direction. That is a real confusion, and fine to leave in.
- **Noticing change.** Climbing needs a comparison with the last tick. Three ways to get it, from least to most built in:
  1. **Let it emerge.** The network can already do this, because a signal takes one tick to pass through a hidden neuron. If smell feeds "move forward" directly with weight +1, and also through a hidden neuron with weight -1, the second path subtracts the previous smell from the current one. But the hidden neuron passes on only fired or not, so the effect is weak. With the hidden neuron's bias at -0.5, the output's bias at 0, no other connections, and a smell of 0.5 now, the creature moves 54% of the time if the smell was 0.45 a tick ago, and 46% if it was 0.55.
  2. **Neurons that adapt,** a general building block that responds to change in whatever it receives. See #13.
  3. **An input for the change in smell since the last tick.** It helps only if scaled up, for example to relative change: the raw change of 0.05 in the example gives 55% and 45%, no better than the first way.

  Start with the first. If climbing doesn't evolve, try the second. The third hands creatures the answer, so it is mainly useful as a comparison.

To test: smell alone against today's directional sensors, then against the other ways of noticing change if needed.

## 6. Creature interaction

Status: open | Created: 2026-12-27 | Revised: 2026-12-29

Nothing about interaction has been explored yet. Creatures only block each other's way and compete for food. Letting them sense each other could be powerful.

The old `boids` simulations made flocks from three local rules: don't crowd, face the way your neighbors face, and stay near them. There the rules were written by hand. Here the question is whether anything like them emerges, shaped by finding food and avoiding danger.

- **Sensing.** A smell that every creature gives off, separate from the smell of food and built the same way (#5). It is already a combined measure of everyone nearby, which suits boids, where each one responds to the average of its neighbors.
- **Crowding and staying near** could both come from its strength: turn back when it weakens, turn away when it gets too strong.
- **Moving together** could come from its change over time, a kind of velocity sense. If a creature moves and the smell stays the same, its neighbors are probably moving with it. The change shows whether others are getting closer or farther, but not in which direction, so a creature would have to turn and try. Climbing the smell leads toward the flock, mostly toward its nearest members, since they smell strongest. Don't add an input for which way neighbors face: the point is to see whether flocking emerges from simpler parts.
- **Reasons to group.** Others nearby may mean food nearby. Successors start next to each other, so neighbors are often relatives.
- **It has been done with signals.** [Witkowski and Ikegami (2016)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4847771/) evolved agents that couldn't sense food, only each other's signals. Agents near food gained energy without knowing it, and lived to signal; those far away died. So a crowd tended to mark food, and creatures that stayed with the crowd did better than ones that wandered. See #11.
- **Reasons to flee.** [Olson and others (2013)](https://arxiv.org/abs/1209.3330) found that predators confused by many targets were pressure enough for prey to evolve swarming. Here there are no predators yet, because creatures can't harm each other. Attacking or eating another creature would have to be added first, with energy passing between creatures. `SPEC.md` lists such transfers as a later layer.
- **How to tell.** Compare the spacing and facing of neighbors with what chance gives, and with creatures that can't sense each other.

**Built (2026-12-28):** creatures can eat each other (`attack` in the configuration), and sense each other with `creature_ahead` and `creature_smell`. They come to attack on purpose if `advantage` is 0 (F39). Still open:

- Attacking only when rich evolved in 3 of 395 populations (F41). Whether it pays among evolved creatures wasn't tested. Attacking whatever their energy doesn't with an `advantage` of 15 (F43). Set aside on 2026-12-29: more tests would tell us about one formula and its settings, not about whether complex behavior emerges.
- Do potential victims come to keep away from others, or to flee?
- Does grouping or spreading out emerge once others are dangerous?
- Offspring are easy victims for richer neighbors. Safer places to split, or parents that protect them, would need more from the world.

Signals that creatures choose to send are in #11.

## 7. Detecting equilibrium

Status: open | Created: 2026-12-27 | Revised: 2026-12-27

Waits for richer behavior to study (#5, #6). Separately evolved populations already differ clearly in strength (finding F12).

Runs often seem to settle into a steady number of creatures and amount of food. That may be the time to measure diversity and pick out strong networks: after some minimum number of ticks, once the trailing means of both counts are stable.

- **What counts as stable.** One option: the means of two back-to-back windows differ by less than some fraction. The windows must be longer than the population's natural swings.
- **How often it happens.** Unknown. Many seeds would tell.
- **Steady counts don't mean evolution has stopped.** In `experiments/evolved-pacing`, wiring was still spreading between 50,000 and 100,000 ticks. So also measure at fixed ticks, to see what the equilibrium rule misses.

## 8. Measuring the diversity of a population

Status: open | Created: 2026-12-27 | Revised: 2026-12-27

Waits for richer behavior to study (#5, #6). Separately evolved populations already differ clearly in strength (finding F12).

Compare networks at one moment. There are two kinds of difference, and they can disagree:

- **Wiring:** while the inputs and neurons are fixed, a genome is a list of numbers of fixed length: one weight (-1, 0, or +1) for each possible connection, and one bias for each neuron. Two genomes can be compared entry by entry. This works well within a population once all its creatures descend from one starting creature, because each neuron then has the same origin in all of them. Between separate lines, hidden neurons are in arbitrary order, but with 6 of them there are only 720 orders, so the closest match can be found by trying all. It gets harder once neurons can be added and removed.
- **Behavior:** give every network the same set of input sequences and compare how often each takes each action. This works for networks of any size, and it ignores wiring that has no effect. Probably the place to start.

Average difference between pairs gives one number for a population. The number of separate families is a simpler companion to it.

## 9. Finding the parts of networks that matter

Status: open | Created: 2026-12-27 | Revised: 2026-12-27

Waits for richer behavior to study (#5, #6). Separately evolved populations already differ clearly in strength (finding F12).

Look for small structures, such as a direct connection from "food here" to "eat", a loop, or a neuron connected to itself, that go along with survival or many descendants.

- **Correlation isn't enough.** Every descendant inherits all of its ancestor's wiring, so useless parts spread along with useful ones. Stronger evidence is the same structure spreading in many separate seeds, as in `evolved-pacing`.
- **To test one,** add it to or remove it from evolved networks and have them compete with unchanged copies, as in `hand-wired-pacing`.

## 10. Preserving networks to seed new worlds

Status: open | Created: 2026-12-27 | Revised: 2026-12-27

Waits for richer behavior to study (#5, #6). Separately evolved populations already differ clearly in strength (finding F12).

Save strong networks and use them to seed new worlds.

- **Saving is mostly solved.** Genomes already convert to and from JSON, `alf run` writes one for every creature, and a world can be started from a list of genomes. What's missing is a file format for a named collection, recording where each genome came from (seed, tick, configuration, commit), and options to save and load it.
- **What "high-performing" means.** Fitness measures from biology and evolutionary computation are a starting point: lifetime, number of descendants, food eaten, energy gained per energy spent. Each is partly luck for a single creature, so average over many: close relatives, or copies of one genome in fresh worlds. Competing in fresh worlds already ranks whole populations reliably (F12); lifetime alone doesn't separate evolved ones.
- **Keep a varied set,** not just the winners, by using the diversity measure (#8). Otherwise a new world would start with near copies.
- **This is us playing god.** Choosing who seeds the next world is selection from outside, on purpose. Keep those runs apart from ones meant to show what emerges unaided.

## 11. Creature signaling

Status: open | Created: 2026-12-27 | Revised: 2026-12-30

A creature gives off a signal that weakens with distance, like a smell (#5), and others can sense it. The signal could carry how strongly the sender smells food, so that creatures out of range of the food can still climb toward it.

- **Sent by choice or always.** If it is an action, evolution decides when to signal. But a creature takes only one action per tick, so signaling would replace moving or eating. A separate output that doesn't compete with actions avoids that.
- **What it carries.** Tied to the smell of food, its meaning is fixed by us. A plain signal, whose strength or timing the network sets, would have to gain its meaning by evolution. Trying the fixed one first shows whether the information is useful at all.
- **Why send it.** Calling others to food costs the sender food. It could still pay if those nearby are mostly relatives. If signaling evolves, check for that.
- **What others found.** In Witkowski and Ikegami (2016, see #6), each agent's network set the strength of its signal, at a small energy cost, separately from moving. Others received the strength divided by distance. Nothing gave the signal a meaning, yet signaling evolved, and agents gathered around food only with it on. Silent agents added to a signaling population took over, and the swarming ended, so watch for freeloaders here too. Newborns were placed at random, so nearness to relatives wasn't what kept signaling going.
- **Separate from other smells,** so that a creature can tell a signal from food.
- **Signaling on finding food** (Eric's original idea, added 2026-12-29). The signal marks a discovery, rather than how strongly the sender smells food. It doesn't have to be a rule: one connection from "food here" to a signal neuron makes a creature call when it finds food, and evolution could find or drop that connection.
- **How it differs from the smell of creatures** (added 2026-12-29). For the creature that senses it, not at all: both are a strength that falls off with distance. The difference is in the sender. Every creature smells the same all the time, so that smell says only that someone is near. A signal depends on what the sender's network does, so it can carry what the sender senses, be held back, or mislead. The simplest version is therefore a creature smell that its network can turn on and off.
- **A call must tell others something they can't sense themselves.** Today food can be smelled up to 10 squares away, as far as a creature can, and a piece feeds one creature. So calling about food would add little and cost the caller. See #31.
- **Senders may learn to keep quiet.** [Mitri, Floreano, and Keller (2009)](https://pmc.ncbi.nlm.nih.gov/articles/PMC2747196) evolved simulated robots without hidden neurons that could give off light with no fixed meaning. Because robots gathered at food, even random light came to show where food was, and others were drawn to it. Robots then evolved to give off less light near food: in the end 61.5% never did there. The robots in a group were not related, and food got crowded.

- **Channon's Geb (2006) worked much like this.** It is a grid world of at most 400 creatures with neural networks, and without food. The only thing a creature senses is the network outputs of others nearby, weaker with distance. Some outputs cause actions, and others do nothing except be sensed. In every run, the first kind of creature to take over turned in circles while fighting and mating. In the example shown, they kept each other active through outputs that cause no action. Then "rebels" arose that sensed those same outputs, turned toward the senders, and attacked them. So a signal that helps its senders can also give them away.

**Tested** 2026-12-29 in `first-signals` (F44). Signaling nearly disappeared in all three worlds, whether or not others could sense it, because it costs energy and doesn't pay the sender. Eric saw the same in a long run in the viewer: after about 200,000 ticks the connections to the signal neuron were still there, but its bias kept it from firing. In another of his runs, a single family lived packed around one cluster of food and kept signaling strongly and often. There, most of those who sense a signal are close relatives of the sender, which could make it pay. `first-signals` didn't record relatives, so whether they explain the populations that kept signaling is open. By the last rule below, we don't tune this version further. Reasons to come back: signals that cost nothing, senders that gain from what receivers do, or graded signals (#33).

**Set aside** 2026-12-30: whether signaling pays among relatives. The question is still open, because no fair test was found. The planned test put 100 creatures that signal in a world with 100 silent copies of them, either clustered by kind or mixed. Clustering only tests the effect of relatives if signalers then keep living next to signalers, and in short trials they didn't. These are trials with 4 to 8 populations, not findings, and their code was not kept:

- **In the worlds of `first-signals`,** 83% of a signaler's neighbors within 10 squares were signalers at the start. By tick 250 this was 57%, against 50% when mixed. Starting areas of 50 by 50 squares instead of 25 by 25 gave 63%.
- **In a world with attacks, twice the food, and ground that doesn't wear out,** relatives stay somewhat closer together, and creatures signaled 23% of the time on average, against 3% with worn ground. The mixed case also placed one of each two offspring on a random square. By tick 1,000, 61% of a signaler's neighbors were signalers when clustered and 45% when mixed. We had required a difference of 20 points beforehand, so the full run was not started.
- **More signaling without worn ground doesn't point to relatives.** Without attacks, creatures there signaled 27% of the time, though few neighbors were relatives. Food may simply be easy enough to get that wasting energy on signals matters less.
- **Reasons to come back:** a world in which families stay together by themselves, or a saved run (seed, settings, and tick) in which one family keeps signaling. Its own creatures could then compete with silent copies in place.

**Built** 2026-12-29 as `signal`, off by default, with groups of actions. The version built: smell is the sense, and signaling is the action that makes it.

- **Sending:** one more output neuron. On each tick that it fires, the creature gives off its smell, at a small energy cost. On other ticks it has none, so it can hide. It replaces the constant smell of creatures.
- **Groups of actions:** today the action with the most votes wins, so a creature does one thing per tick. Actions now come in groups instead. Within a group, actions exclude each other, and the most votes win as now. Different groups act in the same tick: a creature can walk and whistle, but not walk and turn. The first group is turning, moving, and eating. The second is signaling. A group without votes does nothing, so a creature that waits can still signal. Later actions join a group or start one.
- **Sensing:** `creature_smell`, which exists. No new sense.
- **No meaning is given.** Connections from "food here", energy, or the smell of others to this neuron would give it one, and they are for evolution to find. Wiring some by hand shows whether a behavior could pay, though it must then be tested among evolved creatures (F43).
- **To tell whether signals matter,** take evolved creatures and make copies that can't smell others, and other copies that never signal. Then see whether either loses to the originals.
- **Worlds:** with ordinary food, with large finds (#31), and with attacks that pay (`advantage` 0), where signaling could draw attackers.
- **To avoid endless tuning,** decide the settings and the number of experiments beforehand, and move on if nothing comes of them.


## 12. Terrain

Status: open | Created: 2026-12-27

Give the world lasting features that differ from place to place. The first, fertile and barren regions, is built (#4). Next, add regions that creatures can't enter, such as walls and mountains, so that they must find their way around to food and other things that attract them.

- **Walls and smell.** If smell passes through walls, the strongest smell can lead to a dead end, and a creature must move away from it to get around. If smell goes around walls, following it leads to the food. Start with smell passing through: it is simpler to build and harder on creatures. The other way needs smell to spread from square to square.
- **Sensing walls.** Bumping into one would cost energy, like moving into an occupied square. Creatures may need an input for whether the square ahead is blocked, or could notice that their smell didn't change.
- **Making it.** Generate the terrain from the run's seed, with its settings in the configuration.

## 13. Neurons that adapt

Status: done | Created: 2026-12-27 | Revised: 2026-12-27

**Built** as `network.adapting`, off by default.

Give each neuron a slow memory of what it has been receiving, and let it respond to the difference. It then notices change in anything: smell, energy, fatigue, other neurons.

Each tick, a neuron adds up its weighted inputs (its total) and keeps one extra number, a running average of that total:

- It fires with a chance based on `total - average + bias`, where today it uses `total + bias`.
- Then the average is updated by exponential smoothing: `new average = rate * total + (1 - rate) * old average`.

`rate` is a number from 0 to 1. With a rate of 0.2, the latest total makes up 20% of the average, the one before it 16%, then 12.8%, and so on, each 0.8 times the last. The newest 5 totals together make up 67%. So a low rate gives a long memory and a high rate a short one, and only one number has to be stored.

Example, with a rate of 0.2, bias 0, and a total that has long been 0.5 and then jumps to 0.7 and stays there:

| Tick after the jump | Total | Average so far | Difference | Fires |
|---|---|---|---|---|
| before | 0.5 | 0.5 | 0 | 50% |
| 1 | 0.7 | 0.5 | 0.2 | 69% |
| 2 | 0.7 | 0.54 | 0.16 | 65% |
| 3 | 0.7 | 0.572 | 0.128 | 63% |
| much later | 0.7 | 0.7 | 0 | 50% |

- **The rate is inherited and mutates,** one for each neuron, so evolution sets how long each memory lasts. With a rate of 0 and an average starting at 0, a neuron works exactly as it does today, so adapting is something evolution can take up gradually.
- **A long memory makes steady trends stand out.** Take a neuron with weight +1 from smell, bias 0, and nothing else, while the smell changes by 0.05 every tick. With a rate of 1 it compares with the last tick only, and fires 55% of the time while climbing and 45% while descending. With a rate of 0.2 the difference builds up to 0.25, and it fires 73% and 27%.
- **A variant driven by firing.** The average follows the neuron's own firing instead of its total, so firing makes it less likely to fire again. Many real neurons do this. It could lead to habituation and rhythms.
- **Settled:** the average starts at 0 after a split. Any neuron can adapt, and a rate that mutates is redrawn, either to 0 or to a random rate.
- **Not needed to follow smell:** today's neurons can do that when wired by hand (F20). Adapting could still make it easier for evolution to find.
- **To test:** whether rates above 0 spread in many seeds, first with smell (#5), and whether those creatures beat ones fixed at 0. Then compare with delays (#16).

From research:

- Bacteria compare the last second with about the 3 seconds before it, and mutants without the slow chemical step lose the comparison ([Segall, Block, and Berg, 1986](https://pmc.ncbi.nlm.nih.gov/articles/PMC387059)).
- Neurons that adapt gave simulated spiking networks a much longer working memory ([Bellec and others, 2018](https://arxiv.org/abs/1803.09574); [Salaj and others, 2021](https://elifesciences.org/articles/65459)).
- In small evolved spiking networks, timing mattered more than weights: evolved delays and time constants solved logic tasks with all weights equal, and delays helped most ([Habashy and others, 2024](https://arxiv.org/abs/2404.14325)). See #16.

## 14. Core mechanics

Status: open | Created: 2026-12-27

A running list of the parts the world is made of, like the systems in a video game. The question behind it: **what is the smallest set of simple mechanics that leads to the most complex emergent behavior?** Not to be answered now. Keep the list current as mechanics are added or dropped.

| Mechanic | State |
|---|---|
| Energy: gained from food, spent on living and acting | built |
| Fatigue: limits how fast energy can be used | built |
| Inputs: food here, smell, own energy, own fatigue | built |
| Actions: turn, move, eat, wait | built |
| Neurons that fire at random, with a bias and weights | built |
| Delay: one tick from neuron to neuron | built |
| Memory: loops of connections | built |
| Inheritance: splitting, with mutated wiring | built |
| Space: one creature to a square, a world that wraps around | built |
| Fertile and barren ground | built, #4 |
| Food that decays | built, #4 |
| Old age: death grows likelier with age | built |
| Food left by the dead | #18 |
| Sensing age, inherited lifespans | #19 |
| Ground that wears out | built, #4 |
| Food that spreads, seasons | #4 |
| Weight: stored energy makes moving harder | #20 |
| Smell of food | built, #5 |
| Creatures sensing each other | #6 |
| Signals | #11 |
| Terrain | #12 |
| Adapting neurons | #13 |
| Vision | #15 |
| Evolvable delays | #16 |
| Networks that grow and shrink | #17 |

Before adding one, ask whether existing mechanics can already produce the behavior. After adding one, test what is lost by taking it away.

[Taylor (2015)](https://arxiv.org/abs/1507.07403) offers one way to look for what is missing. He argues that evolution keeps producing new things only if five conditions hold:

1. Individuals survive long enough to reproduce.
2. A practically unlimited variety of individuals and interactions is possible.
3. Offspring can be more complex than their parents.
4. Mutations usually lead from one workable individual to another.
5. Something keeps pushing evolution on, such as other evolving creatures or a changing environment.

By that list, alf is weakest on 2, 3, and 5: networks can't grow (#17), creatures hardly interact, and the environment never changes.

## 15. Vision

Status: open | Created: 2026-12-27

For much later: let creatures see things at a distance and in a direction. Smell is dominated by whatever is nearest, so sight could be better for following the center of a group (#6). It needs a line of sight, which walls would block (#12).

The same question applies to all senses: which ones should tell a creature the direction something comes from, such as a signal (#11), and which only its strength?

## 16. Delays that evolve

Status: open | Created: 2026-12-27

Give each connection a delay in ticks that is inherited and mutates. Today a signal from an input arrives in the same tick, and one between neurons takes exactly one tick.

- **What it allows.** Comparing now with a chosen moment in the past: smell with weight +1 and no delay, plus smell with weight -1 and a delay of 3, gives the exact change over 3 ticks. It also allows rhythms.
- **Sequences,** with delays alone. Say a neuron has bias -1.5 and two connections with weight +1: from A with a delay of 2, and from B with none. If A comes on for one tick and B follows 2 ticks later, both arrive together and the neuron fires 88% of the time. If B comes first, they never meet, and it fires 12% of the time on each. Adapting alone can't do this reliably, because it blends the recent past into one number. A chain of hidden neurons can already delay a signal, but it uses up one neuron per tick, and each passes on only fired or not, with some error.
- **What it needs.** Each neuron and input must remember its last few outputs. The comparison above also takes two connections from the same input to the same neuron, which the genome doesn't allow now, or a second copy of the input, which it does.
- **Compared with adapting neurons (#13).** Those need one mutation to notice change, and blend the recent past. Delays need two matching connections, but pick out exact moments and can do more than notice change.
- **To test:** four kinds of creature, with neither, adapting only, delays only, and both. Build adapting neurons first, after smell (#5).

In small evolved spiking networks, delays were the most useful of the timing features tried. See the sources in #13.

## 17. Networks that grow and shrink

Status: open | Created: 2026-12-27 | Revised: 2026-12-30

Let mutations add and remove neurons, inputs, and outputs, so that offspring can be more complex than their parents, or simpler. Moved here from the later layers in `SPEC.md`.

- **A cost for size.** Charge energy for each neuron, and perhaps each connection. Otherwise nothing holds back useless growth.
- **Small steps.** A new neuron should change behavior little at first, for example by starting with no outgoing connections or by being placed in the middle of an existing one.
- **Ids.** The genome already stores neurons as lists with ids. A new neuron needs an id that is unique in its world, so that relatives can still be compared (#8).
- **Storage.** Make the genome's connections a `BTreeMap` from (receiver, sender) to weight, so that adding and removing one is simple. Not a `HashMap`, whose order differs between runs. The running network stays grouped by receiver. If networks reach hundreds of connections, consider flat arrays (CSR) for it. Its structure doesn't change during life.
- **Absent is not 0.** A connection with a weight of 0 exists and can be learned. An absent one can't.
- **Starting large is not the way** (2026-12-28). Populations started from random networks with 24 or 96 hidden neurons adapted more slowly than with 6 (F37). One reason may be that a large random network seldom connects a sense directly to an action. A network that starts small and grows would keep the direct connections it already has. To test it, the world has to offer something that a small network can't do.
- **It could start from no hidden neurons at all** (2026-12-28). In today's worlds, creatures without any did as well as creatures with 6 (F38).
- **When extra neurons could pay** (2026-12-30). Action neurons can pass on signals without their action being taken, so they can stand in for hidden ones (F53). Extra neurons should pay only in a task that needs more signals at once than there are spare action neurons, or if evolution finds it easier to use a neuron that has no other job. The second was not so where it was tested: populations with 6 hidden neurons found the combination no more often than those with 0, which was never (F54).
- **NEAT** (2026-12-30, Eric's example) evolves the structure of networks along with their weights, starting small. Its real-time variant, rtNEAT, replaces individuals one at a time, as our world does already. Eric has seen versions that apply to a single individual as it lives. Look for those before building this.
- **Growing within a life** (2026-12-30). Today's learning can change a connection but never make one. A creature could grow a connection from a sender whose activity often came before a gain in energy, and drop connections whose weights stay near 0. Evolution could add the neurons, and learning find useful connections for them.

## 18. The dead leave food behind

Status: open | Created: 2026-12-27

When a creature dies of age, the energy it held is lost. Leave it behind as food instead, on its square and those around it. A creature with 100 energy is worth ten pieces of food. This matters only once creatures can die with energy left, as with old age.

- Energy would then pass between creatures, a first step towards food chains (#6).
- A death in a packed clump would feed the neighbors, and open a square to split into.
- Smell (#5) would point to the dead with no extra rule.
- To decide: whether all the energy is returned or only a share, and what happens when the squares around already have food. Each square holds one piece today.

## 19. Sensing age, and lifespans that evolve

Status: open | Created: 2026-12-27

Lifespans are the same for every creature, and creatures can't sense their age. Two later steps:

- **Age as an input,** like energy and fatigue. Something like an age-related drive to eat or to reproduce could emerge. Reproduction isn't a choice today: splitting happens by chance above an energy level, if there is room. So an old creature could only prepare for it, by eating more or moving to where there is room. Splitting as an action (#1) would let age affect it directly.
- **Lifespan as an inherited trait.** It needs a cost for living longer, or evolution will probably just push it upward.

## 20. Stored energy has weight

Status: open | Created: 2026-12-27

Storing energy is free and unlimited, so creatures boxed in on rich ground pile up hundreds. When space opens, one of them can split several times in a row, which may let wealth and location matter more than a good network.

Give stored energy a cost. For example, moving could cost more the more a creature carries: `move_cost * (1 + energy / 100)`. An action adds as much fatigue as it costs, so heavy creatures would also be slower with no extra rule. With 500 energy, a move would cost 6 and take three ticks of rest to recover from. The shape is open: `(1 + energy / 100)^exponent`, with 1 for linear and less for a gentler cost. Try 1 first, then 0.75 and 0.5.

- It is a trade-off, not a punishment: reserves are also what carries a creature across barren ground. That matters most once ground wears out (#4).
- It doesn't affect a creature that never moves. A cost per tick for storing energy would.
- With interaction between creatures (#6), a heavy creature would also be slow to escape and worth more to eat.

## 21. More variation, between generations and within a life

Status: open | Created: 2026-12-27

Evolution misses useful wiring that exists, such as following smell (F18, F20). More variation might help it get there. Two different kinds:

- **Between generations:** more or larger mutations. Today each possible connection has a 1% chance of being redrawn at a split, and biases shift by about 0.1. Higher rates try more wirings, but also break good ones more often. The rate could itself be inherited, so that evolution sets it.
- **Within a life:** a creature's connections or biases change as it lives, a lot when young and less with age. Random changes alone would be mostly harmful, because nothing tells good ones from bad. They need feedback, for example keeping changes that were followed by a gain in energy. That is learning. Each weight is already stored separately at birth and now, to allow for this. To decide: whether what is learned is passed on at a split.

**Tested so far (F21, F22):** more or larger mutations didn't help evolution find smell following, and one connection is already enough to profit from it. Learning within a life is now #22. Later, with real weights, noise of 0.033 in weights and biases was too small and 0.1 or more was good, and it mattered little whether 2 values changed at a split or all of them (F31).

To test first, since it needs nothing new: whether smell following evolves with higher mutation rates, more hidden neurons, or more time. Also which of its connections help by themselves, as in `hand-wired-pacing`. If each is useless without the others, evolution has no path to follow.

## 22. Learning within a life

Status: open | Created: 2026-12-27 | Revised: 2026-12-30

**Built** as `learning`, off by default. It works in the lab (F25) and pays in a normal world (F26). With random networks, passing on learned weights helps, but learning rates don't spread beyond chance (F27). It helps both by adding variation and by its direction (F28). Larger mutations do as well in the end (F31), so for now learning only gives a faster start. Learning biases as fast as weights does harm (F30), and about 100 times more slowly it helps a creature alone but not populations (F32). A world where learning should matter more is #26.

**With graded neurons** (2026-12-30), the rule compares whether an action was picked with the chance it had, and only output neurons learn. It works at least as well as the one below (F47), and in the sparse world learning that is passed on gave a lasting advantage (F48). Learning stays, because it may matter more as the world grows more complex. Still open:

- **How hidden neurons could learn,** if they turn out to pay (they still didn't in F51). The surprise of the output neurons could be passed back to them through their connections, which is one step of backpropagation.
- **Other ways for a single creature to learn,** such as changing its own structure (#17).

Let weights change during life, by a simple rule that uses only what is at hand at each connection, plus the creature's own energy.

A connection leads from a sender (an input or a neuron) to a receiver (a neuron). Each connection stores one extra number, its **trace**: whether the receiver has recently fired more or less than expected while the sender was sending a signal. It is 0 at birth. After every tick, for each connection:

1. `trace = keep * trace + (fired - p) * signal`
2. `weight = weight + rate * energy change * trace`

- `signal` is what the sender sent, `p` is the receiver's chance of firing, and `fired` is 1 or 0.
- `energy change` is what the creature gained or spent this tick, divided by the energy in a piece of food. The halving at a split doesn't count.
- `keep` (0 to 1) sets how slowly the trace fades, and `rate` how fast weights change.

So if a neuron did something and energy then rose, it becomes more likely to do that again in the same situation. This is close to REINFORCE (Sutton and Barto, Reinforcement Learning, 2nd edition, 13.3).

**Decided:**

- Weights become real numbers, inherited and during life, with no limits. Weights of only -1 and 1 stay available as a setting, so that earlier experiments repeat.
- The energy change is used as it is. Subtracting its recent average made no clear difference (F25).
- No neuron with the special job of teaching. An evolved signal in place of energy is set aside.

**Open:**

- Which weights offspring start with. Learned ones did far better (F26, F27).
- Whether weights need something to keep them from growing. In the lab they reached 9 to 12 at a high rate, but in a normal world growth slowed at 2 to 7.

**What to expect:** in the sparse world, a scratch measurement gave a median of 18 ticks between meals and about 2 meals between splits. So the trace must fade slowly (at a `keep` of 0.95, 40% is left after 18 ticks, and at 0.8, 2%), and there is little time to learn in one life.

**Experiments, each only if the one before works:**

1. **Lab.** One creature alone, with plenty of energy and no splitting, aging, or mutation, so that only learning can improve it. Can it learn to eat, and then to follow smell?
2. **World.** Do learners beat identical creatures that can't learn, with and without passing on what they learned?
3. **Evolution.** First, does learning help creatures with random networks, at a fixed rate and with mutation? Then, with an inherited rate that starts at 0, does learning spread, and do learners beat copies with learning turned off?
4. **Direction or variation?** Handing down learned weights also gives selection more variation. Compare with changes of the same size in random directions, by flipping the sign of each connection's change at random. If populations gain as much, learning acts only as extra mutation. Done: both matter (F28).
5. **Would more mutation do?** Learning moves weights several times further than a third of the usual mutation does. Raise only the mutation of weights, in steps, and compare the best with learning. If it does as well, learning isn't worth its complexity yet. Done: it does as well from 10,000 ticks on (F31).

## 23. Why evolution leaves creatures worse than simple ones

Status: done | Created: 2026-12-27 | Revised: 2026-12-27

**Tested (F24): both are true.** The usual mutation wears good networks down, and at lower rates evolution still doesn't reach them. The remedies to try are less mutation together with learning (#22), and a mutation rate that is itself inherited (#21).

A hand-wired creature with 4 neurons beats evolved ones every time where food is sparse (F23). Two explanations, with different remedies:

- **Mutation wears good networks down faster than selection cleans them up.** Every split shifts every bias, and redraws about 1.4 of the 140 possible connections, which changes one about half the time. Remedy: less mutation, or a rate that is itself inherited.
- **Evolution doesn't reach good networks from random ones** in the time it has. Remedies: more time, better starting networks, or learning (#22).

**To test:** start a world with hand-wired smell followers, let them mutate as usual, and see whether their descendants keep their strength against the originals. If they get worse, it is the first. If they hold or improve, it is the second. Repeat with several mutation rates.

## 24. Learning rates that follow the evidence

Status: open | Created: 2026-12-27

Give each connection its own learning rate (#22). If the changes to its weight keep pointing the same way, raise the rate. If they keep flipping, lower it. So a connection learns fast once the evidence is consistent, and noise has less effect.

This grew out of an earlier idea, a tally that collects evidence before a weight of -1, 0, or 1 jumps a whole step. With weights that are real numbers, the tally isn't needed for that.

It needs many meals to build up evidence, and there are only about 2 between splits. So first see whether learning works with one rate, and whether what is learned is passed on.

## 25. Evolved preferences

Status: open | Created: 2026-12-27

Creatures learn only from their energy (#22), so the reward for approaching food comes with the meal. Smaller rewards on the way would teach faster. Instead of choosing them ourselves, let evolution do it.

Each creature inherits one number for each sense: how much it likes that sense to rise. They all start at 0 and mutate. Learning then uses

`reward = energy change + sum over senses of liking * (value now - value a tick ago)`

in place of the energy change alone. A creature might come to like the smell of food, dislike fatigue, or something we wouldn't guess. What they come to like is a result in itself. We open the door, and don't tell creatures to walk through it.

- **Change, not level.** If a strong smell were itself rewarding, a creature could sit in it and never eat. With changes, going in and back out adds up to 0. In reinforcement learning, rewards of nearly this form are known to leave the best behavior the same (Ng, Harada, and Russell, 1999).
- **Eating lowers the smell,** so a creature that likes smell gets a small penalty with each meal. This matters only if the liking is strong compared with a meal.
- **It needs learning.** With a learning rate of 0, likings do nothing, so nothing selects for them.
- **To test:** first set the liking for smell by hand, and see how many fewer meals it takes to learn to follow it in `learning-lab`. Then let likings evolve from 0, and see whether they move the same way in many seeds.

## 26. A world that changes faster than evolution

Status: open | Created: 2026-12-28

In today's world the same behavior is always right: go toward the smell and eat. Evolution can wire that in, so learning adds only a faster start (F31). Learning should matter when what is right changes too fast for evolution to follow, or differs from one life to the next.

One way: two kinds of food, each with its own smell. One gives energy and the other costs it, and which is which changes from time to time. The rules don't tell creatures what to do. They only make it useful to find out.

- **How fast it changes is the main setting.** A generation is about 55 ticks. If it changes over many generations, evolution or passing on learned weights can follow. If it changes within a life, only learning can. A life has about 2 meals, so creatures may need longer lives to have anything to learn from.
- **To test:** at several speeds of change, do learners beat creatures that can't learn, each with the best mutation found for it?
- **A more natural way than a clock** (2026-12-28): which food is toxic depends on the place. The world stays the same, and change comes from moving around. The size of the regions sets how often a family line meets a change. The second food itself is built, as `world.food_b`, with one value everywhere. Creatures learn to eat it only where it pays, in about 10,000 ticks with learning passed on and 30,000 without (F34). Regions are built too, as `world.food_b.trade`. Creatures became fitted to one region and didn't handle both (F35). A creature wired by hand can remember what its last bite did, but that didn't beat simpler diets (F36). Passing the memory on to offspring was considered and dropped (#28).
- **What F32 and F33 add:** learning within one life did nothing or did harm, even with 14 meals per life, and a creature alone needed thousands of ticks to learn well. So a change within a life is probably too fast for today's learning. Passing on what is learned may win if the world changes too fast for mutation, but slowly enough for a family line to relearn over many lives.
- Different foods are also listed in the later layers of `SPEC.md`.
- It would be a fairer test of evolved preferences too (#25).

## 27. Which inputs do evolved creatures use?

Status: open | Created: 2026-12-28

In a single run watched past 100,000 ticks, many creatures had no connection from the energy input, or only one. Most had connections from smell and fatigue, often with large weights. Possible reasons, none tested:

- **Smell and fatigue bear more directly on what to do next.** They change from tick to tick and say something about whether to move or rest. Energy changes slowly, and eating pays at almost any level of energy.
- **Chance.** About a third of random networks with the default wiring have no more than one connection from energy. After so long, the creatures in one run may largely share a recent ancestor, so they can amount to a single case.

**To test:** over many separate runs, compare the number and size of the connections from each input with those of random networks. Then cut each input's connections and see how much worse the creatures do, since a connection can exist without mattering.

The answer may depend on the world. A creature that remembers what a bite did has to sense the change in its energy, so a toxic food could make that input matter more.

## 28. Offspring keep the parent's activity

Status: dropped | Created: 2026-12-28

**Dropped, not tested:** a split should erase what a creature remembers. Wiring is inherited. Memory held in the firing of neurons is a passing state of one creature, and shouldn't be.

At a split, both offspring start with every neuron silent and nothing they are used to. So anything the parent remembered in the firing of its neurons is lost, though both offspring come from its body and keep its fatigue and position. A creature in our worlds splits after about 2 to 14 meals, which leaves little time to use a memory (F36).

Instead, each offspring could start with the parent's latest firing and running averages. It is a general rule, and says nothing about what is worth remembering.

- **To test first:** the hand-wired creatures of `remembered-bite`, with and without this. Only if a memory then pays is it worth asking whether evolution finds one.
- **Room for it:** that memory took 9 hidden neurons and creatures start with 6. So this goes together with larger or growing networks (#17).

## 29. Fights that either creature can win or both can lose

Status: open | Created: 2026-12-29

Attacks are one-sided now. The attacker pays 5 energy and either eats its victim or doesn't, and the victim risks nothing but being eaten. A more general rule would be a fight: at least one creature starts it, as now, but there are three outcomes.

- **The creature that started it wins.**
- **The other creature wins.** So attacking a stronger creature is dangerous, not only costly.
- **Both lose.**

**How to decide:** the same Elo-like formula, with energy as the rating. The chance of winning depends on the difference in energy, and a second quantity sets how often both lose. For example, both could lose more often when their energies are close. As with attacks, it should be a pure function that is easy to change.

**Open questions:**

- What does losing mean: death, or a loss of energy? If both lose, do both die, or do both only pay?
- What does the winner get? Now an attacker gains two thirds of its victim's energy.
- Does starting a fight help or hurt? `advantage` now works against the attacker. In a fight it could be 0, or favor either side.
- What happens if both creatures attack each other in the same tick: one fight, or two?

**What it might change:** a rich creature would be dangerous to attack, not only hard to eat, so sensing another creature's strength could become worth something. Now creatures can sense that another is ahead, but not how much energy it has. See #6 for what is built, and F39 and F40.

## 30. Faster and larger worlds

Status: open | Created: 2026-12-29

Measured on an M1 MacBook Air with `cargo run --release -p alf-core --example speed`, on one core. A tick of a settled default world takes about 60 microseconds with 118 creatures on 100x100 squares, and 1,600 with 2,450 creatures on 400x400.

- **Growing food is the largest cost.** The ground takes about 45% of a tick in those worlds, and up to 90% where creatures are few. Squares are tried at the rate of the most fertile one, and most are then rejected. Trying each region at its own highest rate would waste fewer. It would change the random numbers, so old runs would no longer repeat.
- **Creatures choosing in parallel, tried in a prototype.** Each creature got its own random generator, made from the seed, the tick, and its number, so results didn't depend on the number of threads. With 118 creatures, a tick became about 20% slower, because handing out the work costs more than it saves. With 2,450 creatures it became 18% to 20% faster, and with 8,088 about 20%. Choosing itself became 2 to 3 times faster, but the rest of a tick still runs on one core.
- **Experiments are better served by running worlds at the same time,** which they do already: one seed per core, with nothing to hand out within a tick.

Worth doing when worlds of more than about 1,000 creatures are needed. Then both the ground and the choices should be done, since either alone gains little.

## 31. Food finds too large for one creature

Status: open | Created: 2026-12-29

**Built** 2026-12-29 as `world.patches`, off by default. Tested so far only together with signals (F44), which patches didn't keep alive. The first test below was done 2026-12-30 in `smell-of-others` (F45): creatures use the constant smell of others with ordinary food and with some patches, but showed no clear use of it with food mostly in patches. So patches didn't make others more worth following.

Now and then, let a small spot fill with ordinary pieces of food, enough for many meals, such as a patch of 10 by 10 squares. Today each piece feeds one creature, and can be smelled as far away as a creature can. So nobody gains from knowing what others have found.

- **Why.** With large finds, where others are and what they do says something about where food is. That could make it pay to follow others, gather, call (#11), keep quiet, or drive others off (#6, #29). None of these is told to creatures.
- **A dense patch, not one rich piece.** Only one creature fits on a square, so the first to arrive could keep a single rich piece to itself. A patch has room for many.
- **Rare for a creature, but not for the world.** In the world of the recent experiments, about 240 creatures eat about 16 pieces per tick, and one lasts about 120 ticks and eats 8. A patch of 25 pieces every 200 ticks would be under 1% of their food, too little to shape evolution. A patch of 100 pieces every 25 ticks would be about a quarter. Even then, only about 1 creature in 7 would have one appear within 10 squares during its life.
- **The same food in total.** Take what the patches add from ordinary growth, so that a difference comes from how food is spread and not from how much there is. The configuration doesn't do this by itself, so each experiment must. In a trial with 4 seeds in the world of the recent experiments, adding the default patches raised the food eaten per tick from 17.9 pieces to 21.1. With ordinary growth cut to 75%, it was 16.8. So a cut to about 80% should come close.
- **It needs no new sense at first.** Creatures that found food stay near it, so their smell alone may come to mean food.
- **To test first:** do creatures come to use the smell of others? Take evolved creatures, cut their connections from `creature_smell`, and see whether they lose to unchanged ones. Compare with the same amount of food spread out as now.
- **Then** let networks turn a smell of their own on and off (#11), and see whether creatures call at a find, keep quiet, or neither, and whether that depends on relatives being near.
- **A source made by the creatures themselves** would be the dead (#18), though one body holds only a few meals.

**Why this fits** [Taylor (2015)](https://arxiv.org/abs/1507.07403), see #14. He says that evolution keeps going only if what pays keeps changing, because of other evolving creatures, because creatures change their surroundings, or because they move to new places. Here what pays would depend on what the others do.

## 32. Measuring whether evolution keeps going

Status: open | Created: 2026-12-29

We test for single behaviors that we think of beforehand. A general measure would show whether anything new and useful still appears, even if we can't name it. Bedau and Packard proposed one, and Channon (2006) improved it and applied it to Geb (#11).

- **The idea.** Pick a kind of inherited part, such as a connection between a given sender and receiver with a given sign. Count how long each part stays in use. Parts that help should last longer than chance allows, and new ones should keep reaching that point.
- **What chance allows** comes from a second population, the shadow. It has the same births, deaths, and mutations as the real one, but who dies and who splits is picked at random. Channon resets the shadow to the real population every 1,000 steps, so that the two stay comparable.
- **What it needs.** With a fixed set of neurons, only so many different connections are possible, so novelty must run out. The measure becomes interesting once networks can grow (#17).
- **What it doesn't show.** It says that useful parts keep appearing, not what they do. Later creatures in Geb were too complex to understand. That isn't a fault of the model, and may be a sign that it works. It does mean that behavior has to be tested, for example by cutting a sense, rather than read from the wiring. Whether passing the test proves open-ended evolution is a matter of debate, and he is careful about it himself.
- **Length of runs.** Channon's first reported run took 6 million steps, with over 580 million births. A run of 100,000 ticks here has roughly 200,000 (an estimate: about 240 creatures that each last about 120 ticks). At today's speed, 6 million ticks of a default world would take several minutes on one core, so much longer runs are possible.

## 33. Neurons with a graded output

Status: open | Created: 2026-12-29 | Revised: 2026-12-30

**Built** 2026-12-30. All neurons output the value of the sigmoid instead of 1 or 0, and actions are picked by a softmax in which doing nothing has a score of 0. Such creatures competed at least as well as before (F46), and can learn (F47). Random ones died out more often early on (F49). With half the starting spread of weights and biases, that is no longer clear by the limit set, though in the default world it probably still holds (F50). The old kind of neuron is removed. Hidden neurons still gave no clear advantage (F51). A ReLU can be chosen with `network.activation`, for what neurons pass on to each other, and did about as well as the sigmoid (F52). Still to do: comparing the two again in a world where hidden neurons pay. The text below was written before.

Today every neuron is on or off. Its total sets the chance that it outputs 1, through a sigmoid. A rectified linear unit (ReLU) would output an amount instead: `max(0, total + bias)`, which is 0 below a threshold and rises in a straight line above it (Eric's idea).

**What it could add**

- **Outputs that are more than on or off.** The strength of a signal (#11), and later how fast to move (#2) or how much to put into an attack (#29). The energy cost could rise with the amount.
- **No more voting among actions that exclude each other.** The strongest output would win. If all are 0, the creature waits. Today, if the neurons for eating and moving both fire, the creature picks one at random, however strongly each was driven.
- **Hidden neurons that pass on amounts.** One on-or-off neuron can only pass on "a little smell" or "a lot" as a chance of firing. A graded one passes on the amount itself, and through a connection to itself it could hold an amount over time.

**What to watch for**

- **A rule for choosing is still needed.** It compares strengths instead of counting votes.
- **Randomness.** A ReLU always gives the same output for the same input. The randomness of today's neurons is how creatures explore, and learning needs it (#22): its rule compares what a neuron did with its chance of doing it. One way to keep it is to pick an action with a chance in proportion to its strength. If eating has strength 3 and moving 1, the creature eats 75% of the time. It would still need a learning rule that fits.
- **Runaway loops.** A ReLU has no upper limit. One with a connection to itself of weight above 1 could grow on every tick without end. It would need a cap or a leak.

**A first step:** change only the output neurons. Keep on-or-off hidden neurons, choose among the actions of the body in proportion to strength, and let the strength of a signal set both how far it carries and what it costs. Compare it with today's outputs in shared worlds, without learning. If it does well, the kind of neuron could become something that is inherited and mutates, so that evolution decides where each kind is useful.

An alternative without new neurons is to keep the sigmoid and compare the chances of firing instead of what fired. That also replaces voting, and outputs stay between 0 and 1, but none is ever exactly 0. So waiting would need a neuron or a threshold of its own.
