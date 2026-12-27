# What happens when food grows faster in some regions?

40 seeds in each kind of world, evolved for 50,000 ticks with fatigue on and sensed. The average growth rate is 0.002 everywhere, so only its placement differs. The logarithm of the growth rate is a random Gaussian field. Its correlation length is how quickly it changes with distance, in squares, and its log sd is its standard deviation.

"Ground underfoot" is the growth rate where creatures stand, compared with the average square. "Eats with no food there" is how often creatures try to eat on a square without food.

| Correlation length, log sd | Creatures | Ground underfoot | Chooses to move | Eats with no food there | Populations left | Same winner twice |
|---|---|---|---|---|---|---|
| even | 157 | 1.0 | 41% | 7% | 39 of 40 | 94 of 114 |
| 2, 1 | 130 | 1.5 | 41% | 7% | 30 of 40 | 65 of 72 |
| 5, 1 | 142 | 2.0 | 39% | 7% | 34 of 40 | 78 of 87 |
| 12, 1 | 154 | 2.1 | 38% | 7% | 33 of 40 | 72 of 85 |
| 2, 2 | 74 | 17 | 29% | 25% | 15 of 40 | 21 of 21 |
| 5, 2 | 112 | 25 | 22% | 22% | 18 of 40 | 17 of 20 |
| 12, 2 | 153 | 12 | 25% | 14% | 23 of 40 | 31 of 42 |

- **At log sd 2, creatures evolve to camp.** They stay on ground 12 to 25 times as fertile as average, move about half as much, and keep trying to eat on squares that are empty for the moment. This is a different way of life from the roaming seen in even worlds, and nothing in the rules asks for it.
- **At log sd 1, they still roam.** They spend more time on fertile ground, but otherwise behave as in an even world.
- **Patchy worlds are more dangerous at the start.** With log sd 1, 6 to 10 of 40 populations died out, against 1 in an even world. All extinctions came in the first 9,000 ticks.
- **Patchiness doesn't clearly make strength differences plainer.** The same population won both of its two worlds in 88% of pairs at log sd 1, taken together, and 82% in an even world. That gap could easily be chance.
