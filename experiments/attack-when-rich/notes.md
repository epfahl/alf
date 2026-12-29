# Does it pay to attack only when rich?

The world of `eating-each-other`. An attack costs 5 energy, a success gives two thirds of the victim's energy, and `advantage` is how much more energy than its victim an attacker needs to succeed half of the time. Evolved creatures attacked whatever was ahead with an `advantage` of 0, hardly attacked with 25 or 50, and never came to attack more when rich.

Here creatures are wired by hand and don't mutate or learn. All wander by the smell of food and eat in the same way. They differ only in when they attack a creature ahead: never, always, or only above 30, 45, 60, or 75 energy. 40 worlds for each case.

## Habits of whole populations

Started from 100 copies, over ticks 2,000 to 3,000. "Energy per attack" is what was gained from prey minus the 5.5 that each attack costs, averaged over all attacks:

| Attacks | Creatures: `advantage` 0, 25, 50 | Attacks that succeeded: 0, 25, 50 | Energy per attack: 0, 25, 50 |
|---|---|---|---|
| never | 275, 275, 275 | | |
| always | 168, 171, 163 | 44%, 21%, 7% | +7.6, -0.5, -4.2 |
| above 30 | 172, 184, 190 | 50%, 25%, 10% | +9.2, +0.7, -3.5 |
| above 45 | 194, 204, 218 | 62%, 34%, 13% | +12.7, +3.3, -2.6 |
| above 60 | 227, 234, 244 | 77%, 46%, 19% | +16.6, +6.9, -1.1 |
| above 75 | 257, 260, 264 | 85%, 60%, 30% | +19.7, +10.9, +1.6 |

## Contests

100 creatures of each side in a new world for 5,000 ticks. How often the first came out ahead:

| Contest | `advantage` 0 | `advantage` 25 | `advantage` 50 |
|---|---|---|---|
| always, against never | 40 of 40 | 0 of 40 | 0 of 40 |
| above 30, against never | 40 of 40 | 30 of 40 | 0 of 40 |
| above 45, against never | 40 of 40 | 40 of 40 | 0 of 40 |
| above 60, against never | 40 of 40 | 40 of 40 | 4 of 40 |
| above 75, against never | 40 of 40 | 40 of 40 | 32 of 40 |
| above 30, against always | 22 of 40 | 39 of 40 | 40 of 40 |
| above 45, against always | 5 of 40 | 40 of 40 | 40 of 40 |
| above 60, against always | 0 of 40 | 40 of 40 | 40 of 40 |
| above 75, against always | 0 of 40 | 40 of 40 | 40 of 40 |

## What it shows

- **With an `advantage` of 25, attacking only when rich pays, and attacking always doesn't.** Creatures that attack above 45, 60, or 75 energy beat both others in every world.
- **With an `advantage` of 0, attacking always is about as good as it gets.** Holding back below 30 energy made no clear difference, and holding back more lost.
- **With an `advantage` of 50, only attacking above 75 paid.**
- **Attackers make a world hold fewer creatures, and still win.** With an `advantage` of 0, a population that always attacks had 168 creatures, and one that never does had 275. In the same world, the attackers won every time.

## Why evolution may miss it

A creature that attacks only when rich needs two things in one neuron: a connection from "creature ahead" and one from energy. Suppose evolution adds the first one before the second:

- With an `advantage` of 25, the first step alone is harmful: "always" lost to "never" in all 40 worlds. So it is removed before the second can follow.
- With an `advantage` of 0, the first step pays, but the second gains nothing.

Neither world rewards both steps in turn. If this is right, an `advantage` somewhere between 0 and 25 may do so, and evolution may then find it. This wasn't tested. Nor was it tested whether creatures can evolve the needed connections in any world.

**Later:** `steps-to-attacking-when-rich` tested this. With an `advantage` of 15 both steps pay, but evolution still rarely found it.

**Name:** the recorded setup and `results.jsonl` call `advantage` `lead`.
