# Can hidden neurons pay in a world where the ground decides which food is good?

**Combining the two senses pays a lot, but it doesn't take hidden neurons. An action neuron can stand in for one.**

On one kind of ground food A gives 15 energy and food B costs 15, and on the other it is the reverse. Creatures sense the food and the ground under them. One neuron can't by itself eat exactly the good food, because it adds up its inputs. All creatures were wired by hand and walk in the same way.

- **Hidden:** a hidden neuron responds to good B, and its signal makes the creature eat one tick later. Until then the creature either pauses or turns right on the spot.
- **Stand-in:** the same, but the neuron for turning right sends the signal. In the pausing kind it is driven too weakly to turn the creature often, and still sends a signal, which a large weight makes strong enough.
- **All but bad B:** the most that a single neuron can do.
- **Half and half:** 50 creatures that eat only good A, and 50 that eat only good B.

## Contests

100 creatures of each side in a new world for 3,000 ticks, 40 worlds for each. The first creature's share of the living at the end, with the standard error in brackets. Borders between the grounds are about 3 times the correlation length apart.

| First | Against | Length 1 | 2 | 4 | 16 |
|---|---|---|---|---|---|
| hidden, pausing | stand-in, pausing | 35% (6) | 37% (7) | 35% (6) | 33% (6) |
| hidden, pausing | stand-in, turning | 24% (6) | 48% (6) | 68% (5) | 86% (4) |
| hidden, turning | stand-in, pausing | 70% (5) | 45% (6) | 19% (4) | 7% (2) |
| hidden, turning | stand-in, turning | 50% (6) | 49% (6) | 49% (6) | 45% (6) |
| either hidden | all but bad B, half and half, or everything | 98% to 100% | 100% | 100% | 98% to 100% |

Neither creature with hidden neurons was clearly ahead of every creature without them at any size, which was the condition set beforehand for going on to evolution.

## What it shows

- **The world rewards combining senses.** Creatures that did so took over nearly every world from those that didn't, with or without hidden neurons.
- **A spare action neuron does the work of a hidden one.** Action neurons send signals like any other. What the creature does depends on which action is driven most, so an action neuron can carry a signal without its action being taken, as long as another is driven more strongly.
- **Pausing or turning matters more than which neuron sends the signal.** Turning was better in small patches and pausing in large ones. Why is not tested, nor why the pausing stand-in beat the pausing creature with hidden neurons.

**While designing this,** in trials with other seeds, a creature with hidden neurons won all worlds with small patches. It also walked more steadily than the others. Once all walked alike, the advantage was gone.

**Limits:** hand-wired creatures only. Evolution may find the combination more easily with hidden neurons than by giving an action neuron two jobs. One stand-in was enough here, and a task that needs more signals at once than there are spare action neurons would be different.
