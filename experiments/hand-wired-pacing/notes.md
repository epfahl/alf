# Would holding back when tired pay?

80 populations evolved for 20,000 ticks with the fatigue limit on and no way to sense it; 75 survived. Each then shared a world for 5,000 ticks with a copy of itself that differed only in its "move forward" neurons, without mutation. Stamina is 1 when fresh and 0 when used up. Fatigue is 1 - stamina.

| New connection to "move forward" | Change in its bias | Ahead of the unchanged copy |
|---|---|---|
| none | 0 | 38 of 75 |
| stamina, +1 | 0 | 28 of 75 |
| stamina, +1 | -0.2 | 40 of 75 |
| stamina, +1 | -0.5 | 53 of 75 |
| stamina, +1 | -0.8 | 56 of 75 |
| stamina, +1 | -1 | 49 of 75 |
| **fatigue, -1** | **0** | **49 of 75** |
| none | -0.2 | 32 of 75 |
| none | -0.35 | 27 of 75 |
| none | +0.35 | 19 of 75 |

The program now writes the stamina rows as fatigue, -1, with 1 added to the change in bias. They are the same creatures.

- **Pacing pays.** Moving more or less at every level of fatigue doesn't, so the gain comes from responding to it.
- **Stamina and fatigue carry the same information.** For any weight `w` and bias `b`, `w * stamina + b = -w * fatigue + (b + w)`. So "stamina +1, bias -1" and "fatigue -1" are the same creature, and they score the same.
- **They differ in what one mutation does.** The fatigue connection helps by itself. The stamina connection hurts by itself, and helps only once the bias has fallen by about 0.5. A typical mutation moves a bias by 0.1.
