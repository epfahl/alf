# If eating wears out the ground, do creatures migrate?

40 seeds for each setting, evolved for 20,000 ticks. The world is `aging-config.json`: strongly uneven ground, food that decays, and old age at about 1,000 ticks. Each meal takes a share of a square's condition, which multiplies its growth rate. Left alone, a square regains 63% of what it lost in the recovery time.

Averages over surviving populations, for the last 5,000 ticks:

- **Travel:** distance in squares between a living creature and its ancestor (or itself) 1,000 ticks before. Two squares picked at random are about 38 apart.
- **Same places:** correlation between the number of creatures in each 10 x 10 block now and 1,000 ticks before. 1 means that the crowds stay where they are.
- **Boxed in:** share of creatures with no free neighboring square.

| Share lost per meal | Recovery (ticks) | Survived | Creatures | Travel | Same places | Chose to move | Boxed in | Energy |
|---|---|---|---|---|---|---|---|---|
| no wear | - | 36 | 381 | 8.8 | 0.97 | 18% | 28% | 122 |
| 0.05 | 300 | 27 | 297 | 11.5 | 0.94 | 23% | 11% | 52 |
| 0.05 | 1,000 | 28 | 230 | 14.8 | 0.89 | 27% | 3% | 45 |
| 0.05 | 3,000 | 31 | 162 | 17.9 | 0.78 | 33% | 0% | 42 |
| 0.05 | 10,000 | 29 | 108 | 21.3 | 0.60 | 36% | 0% | 42 |
| 0.2 | 300 | 29 | 216 | 16.1 | 0.86 | 30% | 2% | 44 |
| 0.2 | 1,000 | 20 | 159 | 19.6 | 0.75 | 33% | 0% | 42 |
| 0.2 | 3,000 | 21 | 109 | 23.5 | 0.57 | 37% | 0% | 42 |

- **Wear ends camping.** Packed clusters disappear once recovery takes 1,000 ticks or more, and so do the large energy stores.
- **Families travel up to 2.7 times as far.** The slower the recovery, the farther they go and the less the crowded places stay the same. At 0.05 and 3,000, families travelled farther than without wear in all 28 seeds that survived in both worlds.
- **This is drifting more than migration.** Crowds shift gradually. Nothing here shows creatures heading for better ground, and they can only sense food next to them.
- **No sign of adaptation to worn ground.** Populations that evolved on it did no better there against populations that had never known it: ahead in 81 of 160 shared worlds over all settings, about what luck gives. So the change may come from the conditions more than from different networks.
- **Fewer populations survive:** 20 to 31 of 40, against 36. Some die out after tick 3,000, which didn't happen without wear.
