# Backlog

Ideas to come back to. Nothing here is decided or scheduled. The later layers in `SPEC.md` are a separate, ordered list.

## Move decisions from rules into wiring

Could energy and stamina be handled purely by wiring, with no logical checks in the code, leaving evolution to find how to use them? For example, splitting could be an action that a creature chooses, instead of something the world triggers by chance above an energy level.

The open question is where evolutionary pressure would come from without a logical condition. One way to divide it:

- **Rules set consequences**, like physics: an action costs energy, and it fails if the creature can't pay. These can't be wiring, because a creature could evolve to ignore them.
- **Wiring sets decisions**: when to rest, eat, or split.

By that division, splitting is a rule that makes a decision, so it is the first candidate to move. As an action, it would keep its cost and fail without enough energy or a free square. Creatures that split too early would leave weak successors, and ones that never split would leave none, so there is pressure on the timing without a threshold.

## Speeds

Let creatures move at different speeds, such as walking and sprinting. As in many video games, stamina would recover at the slower speed as well as at rest, and only the faster one would drain it.

## Several output neurons per action

Three output neurons per action tied eating more closely to food, but those creatures lost to the one-neuron design in 30 of 40 shared worlds. Giving "wait" its own output neurons didn't help (31 of 40 lost). The reason isn't known. Tested over 40 seeds, 20,000 ticks of evolution, then 10,000 ticks in a shared world.
