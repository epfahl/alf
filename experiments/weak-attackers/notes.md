# Do weak tendencies to attack pay, when the creatures that have them are rare?

`steps-to-attacking-when-rich` found that attacking always pays for hand-wired creatures with an `advantage` of 15, but creatures that evolved there hardly attacked. `advantage` is how much more energy than its victim an attacker needs to succeed half of the time. Mutations are small, so evolution starts from creatures that attack only now and then. If such weak tendencies didn't pay, evolution would have to jump over a gap.

In each world, 10 creatures that attack some of the time started among 190 that never attack. All were wired by hand, and nothing mutated or learned. The attackers ignore their own energy when they choose. How often they attack was measured in worlds of their own, when off food with a creature ahead.

The table gives the average share of all creatures that descend from the 10 after 5,000 ticks, over 200 worlds. They start at 5%, and would stay there on average if attacking made no difference. The standard error is at most 3 percentage points.

| Attacks a creature ahead | `advantage` 0 | 5 | 10 | 15 | 20 |
|---|---|---|---|---|---|
| never (chance alone) | 5% | 5% | 5% | 5% | 5% |
| 6% of the time | 54% | 40% | 29% | 16% | 8% |
| 13% | 76% | 65% | 52% | 27% | 7% |
| 32% | 89% | 85% | 70% | 42% | 5% |
| 57% | 95% | 85% | 75% | 43% | 2% |
| 81% | 95% | 89% | 79% | 39% | 1% |
| 100% | 95% | 90% | 78% | 35% | 1% |

## What it shows

- **There is no gap.** With an `advantage` of 15 or less, creatures that attack only 6% of the time already did better than chance: with 15, their average share grew from 5% to 16%.
- **Stronger tendencies pay more, up to a point.** With an `advantage` of 0 to 10, the share rose with the attack rate up to about 57%, and changed little above that. With 15, it was highest between 32% and 57%, and 100% did no better than those.
- **With an `advantage` of 20, attacking often is harmful.** Creatures that attack 57% of the time or more nearly always died out. Those that attack 6% ended at 8%, 3 standard errors above 5%, which is weak evidence for a small gain.
- **Even good attackers often vanish while they are rare.** With an `advantage` of 15, those that attack 32% of the time were gone in 74 of 200 worlds.

So the explanation suggested in F41 is wrong: weak tendencies to attack do pay among these hand-wired creatures. What keeps evolved populations from attacking with an `advantage` of 15 is still not known.

## What differs from evolution

- A mutation starts in one creature, not 10, so it vanishes by chance more often.
- An evolved creature gets a tendency to attack from a new connection, which mutation can also remove or change again.
- The common creatures here are wired by hand. Evolved ones may leave less to gain from attacking.
