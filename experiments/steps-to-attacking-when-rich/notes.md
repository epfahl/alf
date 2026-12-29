# Do creatures evolve to attack only when rich, if each step on the way pays?

The world of `eating-each-other`. An attack costs 5 energy, and a success gives two thirds of the victim's energy. `advantage` is how much more energy than its victim an attacker needs to succeed half of the time. It is a setting of the world, and creatures don't inherit it.

`attack-when-rich` found that attacking only when rich pays with an `advantage` of 25, although no population in `eating-each-other` came to do it. It suggested a reason: evolution would first have to pass through "always attack", which is harmful with 25. This experiment looks for an `advantage` where both steps pay, and then lets random networks evolve there.

## Hand-wired creatures

100 creatures of each side in a new world for 5,000 ticks, without mutation, in 40 worlds. The creatures differ only in when they attack a creature ahead: never, always, or only above some energy. How often the first side came out ahead:

| Contest | `advantage` 5 | 10 | 15 | 20 |
|---|---|---|---|---|
| always, against never | 40 of 40 | 40 of 40 | 40 of 40 | 15 of 40 |
| above 30, 45, 60, or 75, against never | 40 each | 40 each | 40 each | 40 each |
| above 30, against always | 23 of 40 | 24 of 40 | 32 of 40 | 33 of 40 |
| above 45, against always | 16 of 40 | 25 of 40 | 37 of 40 | 40 of 40 |
| above 60, against always | 0 of 40 | 0 of 40 | 22 of 40 | 40 of 40 |
| above 75, against always | 0 of 40 | 0 of 40 | 5 of 40 | 39 of 40 |

With an `advantage` of 15 both steps pay: always attacking beats never attacking, and attacking above 45 beats always attacking.

A new kind starts rare, so 10 creatures of one kind also started among 190 of another. How often the share of the rare kind grew over 5,000 ticks, out of 40 worlds:

| Rare kind, among common kind | `advantage` 5 | 10 | 15 | 20 |
|---|---|---|---|---|
| never, among never (chance alone) | 8 | 8 | 8 | 8 |
| always, among never | 38 | 32 | 20 | 1 |
| above 45, among never | 37 | 37 | 34 | 34 |
| above 45, among always | 5 | 6 | 8 | 16 |

With an `advantage` of 15, creatures that attack above 45 energy did no better than chance when they started rare among creatures that always attack, although they won when both sides started with 100.

## Evolved creatures

40 random populations for each case, with 0 hidden neurons. They changed by mutation alone, or also learned and passed on what they learned. 395 of 400 populations survived. After 100,000 ticks, creatures off food tried to eat this often (mutation / learning):

| `advantage` | With a creature ahead | With nobody ahead | Populations that attack on purpose |
|---|---|---|---|
| 0 | 60% / 63% | 2.5% / 2.0% | 36 of 39 / 35 of 40 |
| 5 | 39% / 39% | 3.6% / 1.1% | 28 of 40 / 25 of 40 |
| 10 | 13% / 12% | 1.7% / 1.0% | 12 of 38 / 11 of 39 |
| 15 | 2.8% / 3.4% | 1.5% / 0.7% | 1 of 40 / 2 of 39 |
| 25 | 0.9% / 1.7% | 1.1% / 0.8% | 0 of 40 / 1 of 40 |

"On purpose" means that creatures tried to eat at least 10 percentage points more often with a creature ahead than with nobody ahead.

**Rich and poor.** Rich creatures had 60 to 80 energy, and poor ones 20 to 40. A population attacks "clearly more when rich" if its rich creatures attacked at least 10 percentage points more often than its poor ones, and at least twice as often. After 100,000 ticks, 3 of 395 populations did:

| `advantage` | Way | Poor attacked | Rich attacked | Genomes with energy and "creature ahead" exciting the same neuron for eating |
|---|---|---|---|---|
| 10 | mutation | 12% | 32% | 92% |
| 10 | mutation | 27% | 58% | 77% |
| 15 | mutation | 2% | 21% | 51% |

In every other case, rich and poor creatures attacked about equally often on average: the means differ by at most 2 percentage points.

## What it shows

- **Evolution can find attacking only when rich, but rarely does.** Three populations did, two of them with most genomes wired for it.
- **Paying steps are not enough.** With an `advantage` of 15, both steps pay for hand-wired creatures. Yet only 3 of 79 evolved populations attacked on purpose, and 1 attacked more when rich. So the explanation in `attack-when-rich` is incomplete at best.
- **The first step is weaker when attackers are rare.** With an `advantage` of 15, the share of rare creatures that always attack grew in 20 of 40 worlds, against 38 of 40 with 5. This fits the drop in evolved attacking from 5 to 15, but it doesn't explain it alone, because creatures attacking above 45 grew in 34 of 40.
- **The second step is weak too.** With an `advantage` of 5 or 10, where most of the evolved attackers are, attacking above 45 gained nothing clear over always attacking.

Not tested: whether a small tendency to attack pays as much as the all-or-nothing attacks of the hand-wired creatures. Mutations are small, so evolution would start from such tendencies.

## How the measurement was checked

A first version left out the last choice of creatures that split or died in that tick. Rich creatures that ate another often split at once, so their attacks went uncounted. The records of ended creatures now include their last choice. As a check, creatures wired to attack about half of the time, whatever their energy, were measured in the same way: poor ones attacked 56% of the time and rich ones 58%.
