# Backlog

Ideas to come back to. Nothing here is decided or scheduled. The later layers in `SPEC.md` are a separate, ordered list.

## Move decisions from rules into wiring

Could energy and fatigue be handled purely by wiring, with no logical checks in the code, leaving evolution to find how to use them? For example, splitting could be an action that a creature chooses, instead of something the world triggers by chance above an energy level.

The open question is where evolutionary pressure would come from without a logical condition. One way to divide it:

- **Rules set consequences**, like physics: an action costs energy, and it fails if the creature can't pay. These can't be wiring, because a creature could evolve to ignore them.
- **Wiring sets decisions**: when to rest, eat, or split.

By that division, splitting is a rule that makes a decision, so it is the first candidate to move. As an action, it would keep its cost and fail without enough energy or a free square. Creatures that split too early would leave weak successors, and ones that never split would leave none, so there is pressure on the timing without a threshold.

## Speeds

Let creatures move at different speeds, such as walking and sprinting. As in many video games, creatures would recover from fatigue at the slower speed as well as at rest, and only the faster one would add to it.

## Food replenishment

Try other ways for food to come back. Today each empty square grows food with the same small chance per tick (0.002), wherever it is and whatever is around it. Some alternatives:

- Different growth rates, to see how scarcity changes what evolves.
- Food that spreads from nearby food, so that it forms patches and an area can be eaten bare.
- Rates that vary by place or over time, such as fertile regions or seasons.

## Smelling food from a distance

Creatures sense food only on their own square and the ones ahead, left, and right. Give them a sense of smell: each piece of food gives off a smell that weakens with distance `r`, probably as `1/r` since the world is two-dimensional, and smells add up.

To settle:

- **What a creature senses.** The strength at its own square says that food is near, but not where. Direction needs either a comparison between squares (ahead, left, right) or a comparison over time, which takes memory.
- **Range.** `1/r` fades slowly, so with food on many squares the distant smells add up to a strong, nearly even background. A cutoff or a faster decline would keep smell local, and cheaper to compute.
- **Food density.** Smell matters most when food is sparse or patchy, so this goes well with the replenishment ideas.

## Sensing other creatures

Let creatures sense each other, by sight on neighboring squares as with food, by smell, or through signals they choose to give off. A smell is always present and could work like the smell of food. A signal is an action, so it could cost energy and evolve to mean something. `SPEC.md` lists sensing other creatures and signaling as later layers.

## Several output neurons per action

Three output neurons per action tied eating more closely to food, but those creatures lost to the one-neuron design. The reason isn't known. The test ran for only 20,000 ticks, which may be too short, so a longer one could be worthwhile. See `experiments/output-neurons/notes.md`.

## Studying evolved networks

Four questions that build on each other.

### When to look: detecting equilibrium

Runs often seem to settle into a steady number of creatures and amount of food. That may be the time to measure diversity and pick out strong networks: after some minimum number of ticks, once the trailing means of both counts are stable.

- **What counts as stable.** One option: the means of two back-to-back windows differ by less than some fraction. The windows must be longer than the population's natural swings.
- **How often it happens.** Unknown. Many seeds would tell.
- **Steady counts don't mean evolution has stopped.** In `experiments/evolved-pacing`, wiring was still spreading between 50,000 and 100,000 ticks. So also measure at fixed ticks, to see what the equilibrium rule misses.

### How diverse is a population?

Compare networks at one moment. There are two kinds of difference, and they can disagree:

- **Wiring:** how many connections differ between two genomes, and by how much the biases differ. This is simple between relatives, because neurons keep their ids. Between unrelated creatures, hidden neuron 7 in one has nothing to do with hidden neuron 7 in the other, so the hidden neurons must be matched up first, or only inputs and outputs compared.
- **Behavior:** give every network the same set of input sequences and compare how often each takes each action. This avoids the matching problem, and it ignores wiring that has no effect.

Average difference between pairs gives one number for a population. The number of separate families is a simpler companion to it.

### Which parts of networks matter?

Look for small structures, such as a direct connection from "food here" to "eat", a loop, or a neuron connected to itself, that go along with survival or many descendants.

- **Correlation isn't enough.** Every descendant inherits all of its ancestor's wiring, so useless parts spread along with useful ones. Stronger evidence is the same structure spreading in many separate seeds, as in `evolved-pacing`.
- **To test one,** add it to or remove it from evolved networks and have them compete with unchanged copies, as in `hand-wired-pacing`.

### Which networks are worth keeping?

Save strong networks and use them to seed new worlds.

- **Saving is mostly solved.** Genomes already convert to and from JSON, `alf run` writes one for every creature, and a world can be started from a list of genomes. What's missing is a file format for a named collection, recording where each genome came from (seed, tick, configuration, commit), and options to save and load it.
- **What "high-performing" means.** Number of living descendants is easy to count but depends on luck. Competing in fresh worlds against a fixed set of opponents is slower and fairer. How well a network does also depends on the world's rules and on who else is there.
- **Keep a varied set,** not just the winners, by using the diversity measure. Otherwise a new world would start with near copies.
- **This is our choice, not the world's.** Choosing which networks continue adds a goal from outside, which the project has avoided so far. That's fine for experiments, but should be kept apart from runs meant to show what emerges unaided.
