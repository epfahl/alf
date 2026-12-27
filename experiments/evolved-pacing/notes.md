# Does evolution find pacing by itself?

60 seeds each for creatures that sense neither, stamina, or fatigue, evolved for 100,000 ticks with the fatigue limit on. Stamina is 1 - fatigue. The current program leaves out the creatures that sense stamina. Then 5,000 ticks in shared worlds. At the end, 55, 59, and 58 populations were alive.

**Yes, with either signal.** Populations in which most creatures have the pacing connection to "move forward":

| Ticks | Stamina, +1 | Fatigue, -1 |
|---|---|---|
| 20,000 | 6 of 59 | 13 of 58 |
| 50,000 | 17 of 59 | 24 of 58 |
| 100,000 | 29 of 59 | 41 of 58 |

The opposite connection (stamina -1 or fatigue +1) never spread through any population at these ticks, so this is selection and not chance.

**Fatigue seems to get there sooner, but the difference is modest.** At 100,000 ticks it is 71% against 49% of populations. A gap that large would arise by chance about 1 time in 40. That fits `hand-wired-pacing`, where the fatigue connection helps by itself and the stamina connection doesn't.

**Shared worlds point the same way, less firmly:**

| Ticks | Stamina ahead of neither | Fatigue ahead of neither | Fatigue ahead of stamina |
|---|---|---|---|
| 20,000 | 24 of 54 | 28 of 53 | 34 of 57 |
| 50,000 | 25 of 54 | 32 of 53 | 27 of 57 |
| 100,000 | 30 of 54 | 33 of 53 | 36 of 57 |

None of these is clearly beyond chance by itself.

**Changes this slow don't show in 20,000 ticks**, so shorter experiments can miss them.
