# Do several output neurons per action help?

40 seeds, 20,000 ticks of evolution, then 10,000 ticks in shared worlds. The fatigue limit is off. "+ wait" means that waiting also has output neurons. "8 more hidden" has as many neurons as "three", as a control for network size.

| Output neurons per action | Creatures | Chose rest | Energy per creature per tick | Eats with / without food there | Ahead of "one" |
|---|---|---|---|---|---|
| One (default) | 136 | 19% | 1.15 | 61% / 14% | - |
| Three | 116 | 0% | 1.30 | 77% / 20% | 10 of 40 |
| One, 8 more hidden | 131 | 19% | 1.16 | 60% / 14% | 12 of 40 |
| One + wait | 134 | 20% | 1.15 | 59% / 14% | 16 of 40 |
| Three + wait | 118 | 3% | 1.28 | 75% / 19% | 9 of 40 |

Three neurons per action tie eating more closely to food, but those creatures lose. Letting them vote to wait doesn't change that, so losing the ability to rest isn't the explanation. The reason isn't known.

**Caution:** `evolved-pacing` shows that 20,000 ticks can be too short to judge a change.
