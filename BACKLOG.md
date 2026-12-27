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
