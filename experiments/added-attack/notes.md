# Does attacking pay among evolved creatures, if they are given the connection for it?

`advantage` is how much more energy than its victim an attacker needs to succeed half of the time. With an `advantage` of 15, evolved creatures hardly attack (`steps-to-attacking-when-rich`), although even weak tendencies to attack pay for rare hand-wired creatures (`weak-attackers`). There were two possible reasons. Either evolution makes or keeps the needed connection too rarely, or attacking pays less among evolved creatures.

40 populations evolved for 100,000 ticks with an `advantage` of 15, by mutation alone and without hidden neurons. In 37 of them, creatures attacked a creature ahead less than 10% of the time, and only those 37 are used below. In each contest, 10 of a population's creatures were changed and started among 190 unchanged ones from the same population. "Changed" means that a number was added to the weight from "creature ahead" to the neuron for eating. In the last row, the same number was also taken away from the weights to the neurons for moving and turning. Nothing mutated during contests.

The changed creatures start as 5% of all creatures. The table gives their average share after 5,000 ticks, over 20 contests for each population. The standard error is at most 0.6 percentage points with an `advantage` of 15, and 3.1 with 0.

| Added to the weight | Attack rate at 15 | Share at 15 | Attack rate at 0 | Share at 0 |
|---|---|---|---|---|
| nothing (chance alone) | 2% | 4.8% | 3% | 4.5% |
| 1 | 6% | 5.3% | 11% | 11.9% |
| 2 | 14% | 5.1% | 26% | 24.8% |
| 4 | 40% | 3.4% | 53% | 49.4% |
| 4, and 4 less to moving and turning | 63% | 1.7% | 76% | 57.7% |

## What it shows

- **With an `advantage` of 15, attacking doesn't pay among evolved creatures.** Weak tendencies made no clear difference, and strong ones did harm. The most frequent attackers did worse than unchanged creatures in 32 of 37 populations.
- **The change itself works.** With an `advantage` of 0, the same creatures with the same change gained in every population when 2 or more was added.
- **So evolution didn't miss anything here.** Creatures that hardly attack are what selection favors in that world.
- **Hand-wired creatures were a poor guide.** Among them, creatures that attack 6% of the time grew from 5% to 16% with an `advantage` of 15. Whether something pays depends on the creatures it is tried among.

Not tested: why attacking pays less among evolved creatures, and whether attacking only when rich would pay among them.
