# Can one creature learn to eat, and to follow a smell, within its life?

40 creatures per setting, each alone in its own world for 20,000 ticks. They have plenty of energy and never split, age, or mutate, so only learning can improve them. Food is on about 7% of squares.

Each has two neurons for eating, and one each for moving and turning, which adapt at a rate of 0.2. The weights to be learned start at 0: from "food here" to eating, or from smell to moving and turning. The rule is the one in `SPEC.md`, with energy changes divided by the energy in a piece of food.

Meals per 1,000 ticks in the last 4,000 ticks (standard errors are 1 to 6), at `keep` 0.95 and `rate` 1:

| What was left to learn | No learning | Learning | Wired by hand |
|---|---|---|---|
| eating | 8.9 | 19.4 | 18.2 |
| following smell | 18.2 | 80.8 | 51.0 with weights of 1, 85.4 with 4 |
| both | 8.9 | 75.2 | the same |

How the settings matter, for creatures with both to learn:

| Keep | Rate 0.1 | Rate 0.3 | Rate 1 | Rate 3 |
|---|---|---|---|---|
| 0 | 21.4 | 22.0 | 19.1 | 17.6 |
| 0.8 | 24.7 | 38.1 | 58.8 | 65.2 |
| 0.9 | 24.4 | 51.4 | 67.4 | 76.4 |
| 0.95 | 32.5 | 60.9 | 75.2 | 78.8 |
| 0.98 | 48.2 | 70.8 | 79.2 | 75.6 |
| 0.99 | 49.3 | 68.0 | 72.3 | 55.2 |
| 0.95, minus the average | 33.8 | 52.7 | 76.8 | 75.3 |

How many meals it took until the weights from smell averaged 0.5 toward food, for the same creatures at `keep` 0.95: 126 at a rate of 0.3, 38 at 1, and 16 at 3.

- **Learning works.** From meals alone, creatures learned to eat as well as hand-wired ones, and to follow smell better than ones with weights of 1.
- **It needs the trace.** With `keep` at 0, they learned to eat but not to follow smell.
- **Subtracting the recent average of energy changes makes no clear difference,** so the simpler rule is enough.
- **It is slow compared with a life.** Creatures in the sparse world eat about 2 meals between splits, by a scratch measurement. At a rate of 1, smell takes about 38.
- **Fast learning is risky.** At high rates, a few creatures ended up eating almost nothing.
- **Weights keep growing.** At a rate of 3 they reached 9 to 12 on average for some connections.

**Limits:** a creature alone, that can't starve. The network has only the neurons it needs, and the ones that use smell already adapt.
