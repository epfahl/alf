# What changes when creatures can eat each other?

The sparse world with pieces of food worth 15 energy, and one kind of food. A creature that tries to eat where there is no food attacks the creature ahead of it, if there is one. An attack costs 5 energy whether or not it succeeds. If it succeeds, the victim dies and the attacker gains two thirds of its energy. The chance of success is `1 / (1 + exp(-(attacker - victim - advantage) / 15))`, with both energies in it. `advantage` is how much more energy than its victim an attacker needs to succeed half of the time. It was 50, 25, or 0, or attacks were off.

Creatures sensed food here, energy, fatigue, the smell of food, whether a creature was ahead, and the smell of creatures, in every world. Networks started random with 0 or 6 hidden neurons. Creatures changed by mutation alone, or by mutation plus learning passed on. 40 worlds for each case, for 30,000 ticks.

## After 30,000 ticks

Averages over the last 1,000 ticks. "Creature ahead" and "nobody ahead" are how often creatures off food tried to eat:

| `advantage` | Hidden | Way | Creatures | Nobody ahead | Creature ahead | Attacks that succeeded | Eaten per 1,000 ticks | Energy from prey |
|---|---|---|---|---|---|---|---|---|
| off | 0 | mutation | 256 | 5.5% | 6.5% | | | |
| off | 0 | learning | 263 | 3.1% | 3.5% | | | |
| off | 6 | mutation | 262 | 5.5% | 5.8% | | | |
| off | 6 | learning | 267 | 2.2% | 2.4% | | | |
| 50 | 0 | mutation | 250 | 4.5% | 2.8% | 8% | 32 | 0.4% |
| 50 | 0 | learning | 263 | 1.8% | 1.4% | 10% | 31 | 0.4% |
| 50 | 6 | mutation | 258 | 5.6% | 2.8% | 8% | 33 | 0.4% |
| 50 | 6 | learning | 265 | 1.6% | 1.1% | 10% | 19 | 0.2% |
| 25 | 0 | mutation | 251 | 4.5% | 3.2% | 23% | 116 | 1.2% |
| 25 | 0 | learning | 252 | 3.2% | 4.4% | 22% | 109 | 1.2% |
| 25 | 6 | mutation | 239 | 8.7% | 7.6% | 22% | 176 | 2.0% |
| 25 | 6 | learning | 259 | 3.1% | 2.7% | 22% | 94 | 0.9% |
| 0 | 0 | mutation | 202 | 5.6% | 31.0% | 45% | 922 | 10.2% |
| 0 | 0 | learning | 190 | 3.6% | 47.2% | 45% | 1,274 | 13.4% |
| 0 | 6 | mutation | 218 | 10.4% | 19.8% | 46% | 705 | 8.0% |
| 0 | 6 | learning | 200 | 6.4% | 34.8% | 46% | 1,132 | 11.4% |

At least 39 of 40 populations were alive in every case. With an `advantage` of 0, creatures tried to eat more often with a creature ahead than with nobody ahead in 35 of 39, 33 of 40, 24 of 39, and 31 of 40 populations, in the order of the table.

## Rich and poor, and siblings, with an `advantage` of 0

**Correction (2026-12-29):** the shares for rich and poor creatures below leave out creatures that split in the same tick, which are mostly rich ones that had just eaten another. Counted correctly in `steps-to-attacking-when-rich`, rich and poor creatures attacked about equally often. The program here still counts in the old way.

- **Rich creatures (60 to 80 energy) attacked slightly less often than poor ones (20 to 40),** by 2 to 4 percentage points, in most populations. With nobody ahead there was no difference. So creatures did not come to attack when they were most likely to succeed. The direction could come from attacks making creatures poor: one that keeps failing against the same victim loses 5.5 energy each time.
- **Siblings were attacked as often as others.** With a creature from the same split ahead, creatures tried to eat 33%, 48%, 20%, and 34% of the time, against 31%, 47%, 20%, and 35% with any creature ahead. About 20% of the creatures ahead were such siblings.

## Contests after 30,000 ticks

100 creatures of each side in a new world for 3,000 ticks, without learning or mutation. How often the first came out ahead.

**6 hidden neurons against 0, both raised in the world they compete in:**

| Way | Attacks off | `advantage` 50 | `advantage` 25 | `advantage` 0 |
|---|---|---|---|---|
| mutation | 13 of 40 | 10 of 39 | 12 of 40 | 15 of 39 |
| learning | 18 of 40 | 13 of 40 | 14 of 40 | 9 of 40 |

**Raised with `advantage` 0 against raised without attacks:**

| Hidden | Way | In a world with `advantage` 0 | In a world without attacks |
|---|---|---|---|
| 0 | mutation | 24 of 39 | 16 of 39 |
| 0 | learning | 29 of 40 | 13 of 40 |
| 6 | mutation | 21 of 39 | 18 of 39 |
| 6 | learning | 22 of 40 | 11 of 40 |

With an `advantage` of 50 or 25 there was no clear difference in either world.

## What it shows

- **Creatures came to attack on purpose, but only where `advantage` was 0.** The rules didn't tell them to. With an `advantage` of 25 or 50, an attack lost energy on average, and creatures hardly ever tried.
- **Attacks lowered the population, but didn't end it.** With an `advantage` of 0, there were 17% to 28% fewer creatures than without attacks.
- **Hidden neurons still didn't pay.** Creatures with 6 lost most contests against creatures with 0 in all eight cases (104 wins of 318). Attacking whatever is ahead takes one connection.
- **Attacking gave a small advantage at best.** It was beyond chance in one case of four.

**Limits:** it wasn't tested whether potential victims came to avoid others, or whether attacking only when rich would pay. Values of `advantage` between 0 and 25 weren't tried.

**Name:** the program and `results.jsonl` call `advantage` `lead`.
