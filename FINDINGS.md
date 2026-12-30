# Findings

What we have learned by experiment, so that it can be looked up without running it again. `experiments/` has the programs, a result for every seed, and full notes.

Rules for this file:

- **Append only.** New findings go at the end with the next number. They are never removed or renumbered. Refer to one as "finding F4".
- **Each finding has a status and date.** `holds`; `replaced by F9`, when a later result corrects or overturns it; or `outdated`, when the world has changed enough that it may no longer be true. Apart from the status, don't change what a finding says.
- **State the conditions.** A result is only known for the world it was measured in.
- **Say how strong the evidence is,** and include results that showed nothing.
- **Say where it came from:** a committed program and the commit it ran on.

Two worlds are mentioned below. The **original world** is the default of the first version, with no fatigue (`experiments/original-config.json`, up to commit `1331543`). The **default world** has fatigue, as of commit `59fcf5b`: even ground, and food on 60% of squares at the start. The default has since changed twice: to uneven ground and 80%, then to more strongly uneven ground where food also decays (F14). Old age was added after that (F16), then ground that wears out (F17), and smell in place of the sensors for food ahead, left, and right.

Uneven ground is a random Gaussian field for the logarithm of the growth rate. F11 to F13 call its two settings "patch size" and "contrast". They are now `correlation_length` and `log_sd`; nothing has a fixed size.

"Ahead" means that more than half of the creatures alive at the end of a shared world came from that side. Equal sides would each be ahead about half the time.

## F1. Populations need plenty of food at the start

Status: holds | Date: 2026-12-27 | Source: `experiments/starting-food`

In the original world, survival over 5,000 ticks depends on the share of squares that start with food: 0 of 100 populations survived at 5%, 38 at 25%, 81 at 35%, and all 100 at 50% and 60%. Most random creatures starve on about the same schedule in every case; more food gives a few capable ones time to get through.

**Evidence:** strong. 100 seeds at each of 9 levels.

## F2. Fatigue makes early extinction a little more likely

Status: holds | Date: 2026-12-27 | Source: `alf sweep --seeds 200 --ticks 5000`, at `9a02d6d`

In the default world, 191 of 200 populations survived 5,000 ticks with 60% starting food, and 200 of 200 with 80%. Without fatigue, all 100 survived at 60% (F1).

**Evidence:** strong that some die out at 60%. Moderate that fatigue is the cause.

## F3. Evolved creatures far outlive random ones

Status: holds | Date: 2026-12-27 | Source: `alf compare --seeds 40 --ticks 20000`, at `9a02d6d`

After 20,000 ticks in the default world, evolved creatures placed in fresh worlds outlived random ones in 39 of 39 surviving populations.

**Evidence:** strong.

## F4. Three output neurons per action do worse than one

Status: holds | Date: 2026-12-27 | Source: `experiments/output-neurons`

In the original world, creatures with three output neurons for each action ate more selectively, but were ahead of the one-neuron design in only 10 of 40 shared worlds. Letting them vote to wait didn't help (9 of 40). Adding 8 hidden neurons instead also did worse (12 of 40). The reason isn't known.

**Evidence:** moderate. Only 20,000 ticks of evolution, which F8 shows can be too short.

## F5. A fatigue limit makes creatures rest more and spend less

Status: holds | Date: 2026-12-27 | Source: `experiments/fatigue-limit`

Adding fatigue to the original world raised resting by choice from 19% to 29% of creature-ticks, and cut energy spent per creature per tick from 1.15 to 1.00. Slightly more creatures lived on the same food (147 against 136).

**Evidence:** strong. 40 seeds.

## F6. Making exhaustion too costly kills populations

Status: holds | Date: 2026-12-27 | Source: `experiments/fatigue-limit`

When a forced rest recovers 1, half as much as a chosen one, 38 of 40 populations lasted 20,000 ticks. When it recovers 0.25, only 11 did.

**Evidence:** strong.

## F7. Moving less when tired pays

Status: holds | Date: 2026-12-27 | Source: `experiments/hand-wired-pacing`

Adding one connection by hand, from fatigue to "move forward" with weight -1, put evolved creatures ahead of their unchanged copies in 49 of 75 shared worlds. Changing how much they move at every level of fatigue didn't help (19 to 32 of 75).

**Evidence:** fairly strong. Unchanged copies against each other gave 38 of 75.

## F8. Evolution finds pacing by itself, but slowly

Status: holds | Date: 2026-12-27 | Source: `experiments/evolved-pacing`

The connection in F7 was present in most creatures in 13 of 58 populations after 20,000 ticks, 24 after 50,000, and 41 after 100,000. The opposite connection never spread. **So 20,000 ticks can be too short to judge whether something evolves.**

**Evidence:** strong. Whether these creatures beat ones that can't sense fatigue is less clear (33 of 53).

## F9. How a signal is written affects how fast evolution uses it

Status: holds | Date: 2026-12-27 | Source: `experiments/evolved-pacing` and `experiments/hand-wired-pacing`, at `ba098d0`

Stamina (1 - fatigue) carries exactly the same information as fatigue, and any network using one has a twin using the other. But the single pacing connection helps by itself when it comes from fatigue (49 of 75) and not when it comes from stamina (28 of 75), which also needs a change in bias. After 100,000 ticks, pacing had spread in 41 of 58 populations with fatigue and 29 of 59 with stamina.

**Evidence:** fairly strong for the single connection. Suggestive for evolution as a whole: a gap that large would arise by chance about 1 time in 40.

## F10. Slower food growth means fewer creatures, not harder lives

Status: holds | Date: 2026-12-27 | Source: `experiments/scarce-food`

In the default world, halving the growth rate halves the population: 318, 157, 76, 37, and 19 creatures at rates from 0.004 down to 0.00025. The food left on the ground stays about the same (1,833 to 2,195 squares), and so does behavior. The population shrinks until each creature finds about as much as before. Fewer populations survive the first crash. **So a lower rate is not a way to make the world more demanding.**

**Evidence:** strong. 40 seeds at each of 5 rates, though only 2 populations survived at the lowest.

## F11. Very uneven ground makes creatures camp

Status: holds | Date: 2026-12-27 | Source: `experiments/patchy-food`

When fertility varies strongly (contrast 2), creatures evolve to stay on ground 12 to 25 times as fertile as average, move 22 to 29% of the time instead of 41%, and keep trying to eat on squares that are empty for the moment. With milder variation (contrast 1), they still roam as in an even world, though on ground about 1.5 to 2 times as fertile as average.

**Evidence:** strong. Seen at all three patch sizes, with 15 to 23 surviving populations each.

## F12. Separately evolved populations already differ clearly in strength

Status: holds | Date: 2026-12-27 | Source: `experiments/scarce-food` and `experiments/patchy-food`

When two populations from the default world compete in two separate worlds, the same one wins both in 94 of 114 pairs. Luck alone would give about half. Patchy ground didn't clearly change this (215 of 244 at contrast 1). **So competition can rank populations today, without a more hostile world.** How long creatures live can't: evolved ones reached the test's limit of 2,000 ticks in every population.

**Evidence:** strong that they differ. Weak on whether patchiness matters. This compares whole populations, not single networks.

## F13. More starting food prevents most early extinction on patchy ground

Status: holds | Date: 2026-12-27 | Source: `alf sweep --seeds 200 --ticks 5000` with `world.fertility` contrast 1, at `c3f5f4d`

With patch size 12, 168 of 200 populations survived 5,000 ticks with 60% starting food, and 196 with 80%. With patch size 5, 166 and 194.

**Evidence:** strong.

## F14. Decay and strong contrast make lasting barren areas, at some cost in survival

Status: holds | Date: 2026-12-27 | Source: `alf sweep`, at the commit that added `food_decay`

Settings: `log_sd` 2, correlation length 12, and worlds that start at their settled level of food. With growth 0.002 and decay 0.001, 12 of 100 populations survived 5,000 ticks. With growth 0.004, 52 did, and with 0.006, 82. Less decay also helps: at growth 0.002, 49 survived with decay 0.0002. Growth 0.006 with decay 0.001 is now the default; there, 165 of 200 survived 20,000 ticks.

**Evidence:** strong for survival. How creatures behave in this world has not been studied yet.

## F15. Without old age, creatures boxed in on rich ground are close to immortal

Status: holds | Date: 2026-12-27 | Source: `experiments/old-age`

In the default world of `experiments/uneven-config.json`, the oldest creature after 30,000 ticks was over 20,000 ticks old in 26 of 34 surviving populations. Splitting needs a free neighboring square, and about 78% of creatures on the richest ground had none, so they stayed put and stored energy: 4,521 on average, where 120 is enough to be sure of splitting.

**Evidence:** strong. 40 seeds.

## F16. Old age brings turnover to rich ground, but no better competitors so far

Status: holds | Date: 2026-12-27 | Source: `experiments/old-age`

With Weibull lifespans of scale 1,000 and shape 3, births on the richest ground tripled (0.6 to 1.8 per 1,000 creature-ticks), and more generations passed in 27 of 32 seeds. Population size, starvation, and crowding barely changed, and 36 of 40 populations survived, against 34 without old age. After 30,000 ticks, populations that evolved with old age did no better in shared worlds than those without: ahead in 16 of 29 and 16 of 28.

**Evidence:** strong for turnover. Weak on competition: only a large advantage would have shown.

## F17. Ground that wears out ends camping and makes families travel

Status: holds | Date: 2026-12-27 | Source: `experiments/worn-ground`

In the default world with old age, eating was made to lower a square's growth rate, with slow recovery. When recovery took 1,000 ticks or more, packed clusters and large energy stores disappeared. Families moved 15 to 24 squares in 1,000 ticks, against 9 without wear, and crowded places shifted over time. It costs population size (381 creatures down to 109 at the slowest recovery) and survival (20 to 31 of 40, against 36).

It looks like drifting, not travel towards better ground. Populations that evolved on worn ground were no better there than ones that hadn't: ahead in 81 of 160 shared worlds.

**Evidence:** strong for travel and the end of camping. Moderate for no adaptation: a small advantage could have been missed, and runs lasted 20,000 ticks (see F8).

## F18. With today's networks, creatures don't learn to use smell

Status: holds | Date: 2026-12-27 | Source: `experiments/smell`

After 30,000 ticks, creatures that sense the strength of the smell of food were no different from ones that sense only the food under them: in numbers, travel, how much they gather near food, and how they respond to smell getting stronger. Against each other, smell was ahead in 11 of 17 shared worlds in the default world and 14 of 40 where food was sparse. Cutting the connections from smell made no difference (ahead in 12 of 26 and 21 of 40). Sensors for food ahead, left, and right beat neither sense in 19 of 20 and 40 of 40.

**Evidence:** strong that smell isn't used. It doesn't say why: the networks may be unable to follow a smell, or following it may not pay.

## F19. Making each piece of food worth more is what makes food sparse

Status: holds | Date: 2026-12-27 | Source: `experiments/smell`

Slower growth shrinks the population but leaves the food density about the same (F10). With 30 energy per piece instead of 10, and growth cut to a third, food covered about 8% of squares instead of 24%, the population nearly doubled (143 to 272), and all 40 populations survived instead of 26 (creatures that sense smell).

**Evidence:** strong.

## F20. Following smell pays, and today's networks can do it

Status: holds | Date: 2026-12-27 | Source: `experiments/hand-wired-smell`

Creatures wired by hand to move on when the smell gets stronger, and turn when it gets weaker, beat creatures that wander without smelling: 37 of 40 shared worlds in the default world and 38 of 40 where food is sparse. That takes one hidden neuron, as a memory of the last smell, and five connections. With four copies they won all 40 in both. Moving less where the smell is strong did worse than ignoring it.

**So F18 is a failure to find the wiring, not a limit of the networks or a lack of benefit.**

**Evidence:** strong. The opponents were hand-wired, not evolved.

## F21. One connection is enough to profit from smell

Status: holds | Date: 2026-12-27 | Source: `experiments/smell-steps`

One connection from smell to an adapting "move forward" or "turn left" neuron beat wandering in 35 to 40 of 40 shared worlds, for rates of 0.05 to 0.5, whether food was sparse or not. Where food was sparse, one connection to an ordinary "move forward" neuron won 39 of 40. So the wiring in F20 isn't the only way, and evolution doesn't need several changes at once to profit from smell.

**Evidence:** strong for simple hand-wired creatures. Not shown for evolved ones.

## F22. Adapting neurons lead evolution to use smell, but only a little

Status: holds | Date: 2026-12-27 | Source: `experiments/finding-smell`

With adapting neurons, 26 to 30% of evolved creatures had a connection that follows smell, against 8 to 11% with its mirror image. They beat copies of themselves that couldn't smell in 101 of 160 worlds, against 163 of 320 for settings without adapting. They were no better than today's creatures (87 of 160). Five times the mutation made creatures worse (7 of 40). Larger mutations, 18 hidden neurons, and 5 times as long made no clear difference.

**So the number of steps isn't what holds evolution back.** Why a connection that wins easily in simple creatures (F21) doesn't spread through evolved ones is open.

**Evidence:** strong that adapting favors the right wiring, moderate that creatures gain from it. One world only.

## F23. Evolved creatures are poor in general, not only at smell

Status: holds | Date: 2026-12-27 | Source: `experiments/adding-smell`

After 30,000 ticks in the sparse world, evolved creatures lost to a hand-wired wanderer that can't smell in 29 of 40 shared worlds, and to one that follows smell in 40 of 40. That one has 4 neurons and no hidden ones. In the default world they did better against the wanderer, which won 9 of 26, but still lost to the smell follower in 22 of 26.

Giving evolved creatures the connection from smell that wins 37 of 40 in the simple wanderer helped little (25 and 22 of 40), though more than its mirror image (17 and 15).

**So the smell connection isn't just being lost on the way. In these networks it is worth little,** which explains F22. The larger question is why evolution leaves creatures worse than such simple ones.

**Evidence:** strong that hand-wired creatures win. Moderate that smell adds little to evolved ones, since biases weren't tuned after the change.

## F24. The usual mutation wears good networks down, and evolution doesn't reach them either

Status: holds | Date: 2026-12-27 | Source: `experiments/keeping-smell`

Populations started from hand-wired smell followers and mutated as usual. After 3,000 ticks (about 55 generations) they never beat the original in 40 shared worlds, and after 30,000 ticks they did in 5, where 20 would be as good. Changes to connections and to biases each do this alone. At a tenth of the usual rate they held (17), and at a third they first got worse, then nearly recovered (6, 10, 17).

From random starts, no rate from a tenth to the usual reached the smell follower (0 to 2 of 40 after 30,000 ticks). They were still improving.

**So both explanations in backlog #23 are true.** Less mutation keeps good networks but doesn't find them.

This isn't because evolved creatures are only good in the worlds they evolved in. When half of such a world was replaced by smell followers, those took over in 39 of 40.

**Evidence:** strong, for one kind of network in the sparse world.

## F25. A creature can learn to eat and to follow a smell from its own energy

Status: holds | Date: 2026-12-27 | Source: `experiments/learning-lab`

Creatures living alone, without splitting or mutation, started with weights of 0 from food to eating and from smell to moving and turning. With learning they went from 9 to 75 meals per 1,000 ticks. Without it they stayed at 9. Hand-wired creatures got 51 with weights of 1 from smell, and 85 with weights of 4.

The trace is needed for smell but not for eating. Subtracting the recent average of energy changes made no clear difference.

**It is slow compared with a life:** following smell took about 38 meals at a rate of 1, and 16 at a rate of 3, while creatures eat about 2 between splits. So in a normal world it may only help if learned weights are passed on.

**Evidence:** strong, for a small network with just the neurons it needs, in creatures that can't starve.

## F26. Learning pays in a normal world, and passing it on is what makes smell learnable

Status: replaced by F28 and F29 for smell and the comparison with F24; the rest holds | Date: 2026-12-27 | Source: `experiments/learning-world`

In the sparse world without mutation, learners met identical creatures that can't learn. With only smell left to learn, they won 35 to 40 of 40 worlds when offspring got the learned weights, and 0 to 22 when offspring went back to birth weights. With eating left to learn too, they won all 40 either way, since eating can be learned within one life.

Populations that began with weights of 0 and passed on what they learned beat the hand-wired smell follower in 37 or 38 of 40 worlds after 3,000 ticks at an energy change per food and a rate of 1 or 3, and in 39 or 40 after 30,000. Evolution by mutation almost never did (F24). Populations that started good stayed good.

**Evidence:** strong for a network laid out by hand, where learning only sets the weights. Not shown for random networks. Selection among creatures that learned different things may be part of the gain.

## F27. Passing on learned weights speeds up evolution, but learning rates don't spread beyond chance

Status: replaced by F29 for the comparison with F24; the rest holds | Date: 2026-12-28 | Source: `experiments/learning-spreads`

Random networks in the sparse world, with weights that are any number, half of the neurons adapting, and a third of the usual mutation. After 10,000 ticks, populations that learned and passed it on beat the hand-wired smell follower in 20 to 24 of 40 worlds, and those without learning in 8. After 30,000 it was 36 against 26. They also beat populations that evolved without learning in 28 to 33 of 40.

By then, though, learning did nothing for the creature itself: copies with learning turned off did as well or better. With birth weights, learning didn't help (15 of 40).

When the learning rate started at 0 and could evolve, it rose less than in a control where it had no effect (averages of 1.03 and 1.95). With every connection present, it stayed near 0.3, against 1.67 in the control. So high rates are selected against. Whether low rates are selected for isn't shown.

**Evidence:** strong that passing on learned weights helps here, and that high rates are held down. Open whether learning helps by its direction, or only by adding variation for selection to work on. That doubt applies to the part of F26 about inherited weights too.

Without learning, evolution did far better against the smell follower than in F24 (26 of 40 against 0 to 2). Weights that are any number are the likely reason, but this wasn't tested by itself.

## F28. Learned weights help both by adding variation and by their direction

Status: holds | Date: 2026-12-28 | Source: `experiments/learning-direction`

In controls, weight changes were at least as large as learned ones but went in random directions, and were handed down in the same way. In random networks, these controls beat populations without learning in 20 to 34 of 40 worlds, and learned ones in 31 to 38. Learned ones were ahead of the controls in all 18 direct comparisons, with 22 to 36 of 40.

In the smell test of F26, random changes won as often as learned ones (34 to 38 of 40 against 37 and 38). So that test shows that inherited variation and selection are enough, not that smell was learned.

**Evidence:** strong that random changes help. Moderate that direction adds to it: consistent, but most comparisons are within chance taken singly. It is clearest when every connection is present. Not tested: whether a higher mutation of weights would do as well as learning.

## F29. Only populations that learned and passed it on have beaten the best hand-wired creature

Status: replaced by F31, since more mutation does as well; the comparison itself holds | Date: 2026-12-28 | Source: `experiments/same-opponents`

F24 and F27 used different hand-wired smell followers. The one of F24 rarely tries to eat when there is no food, and beats the later one in 40 of 40. Against it, after 30,000 ticks in the sparse world at a third of the usual mutation:

- without learning, populations were ahead in 2 to 5 of 40, whether weights were -1 and 1 or any number, and with or without adapting neurons
- with learning at a rate of 1, in 30
- with every connection present and learning at 0.3, in 36

So F24 stands: evolution without learning doesn't reach it. Weights that are any number helped a little (ahead of -1 and 1 in 29 of 40 in F28's runs), and most together with adapting neurons.

**Evidence:** strong. F28 applies: part of the gain is added variation.

## F30. Learning biases by the same rule as weights does harm

Status: holds for equal rates; F32 covers slower ones | Date: 2026-12-28 | Source: `experiments/learning-biases`

A creature living alone ate 53 to 88 times per 1,000 ticks with learned weights and fixed biases, and 1 to 7 times when its biases learned too, at rates of 0.3 to 3. That is less than without learning. The biases drifted until neurons nearly always fired or never did, after which nothing more is learned. Subtracting the average energy change didn't help.

In evolving populations that passed on what they learned, learned biases made no clear difference at a rate of 0.3, and did clear harm at 1 (ahead of fixed biases in 6 of 40).

**Evidence:** strong, when biases learn at the same rate as weights. A lower rate wasn't tried.

## F31. With larger mutations, evolution does as well as learning, and it matters little how many values change

Status: holds | Date: 2026-12-28 | Source: `experiments/mutation-scope`

In the sparse world with real weights and a third of the usual redrawing of connections, the noise added to weights and biases at each split was varied, and either all of about 40 values changed or about 2, at the same total variance.

- **Size:** with a standard deviation of 0.033 for all values, as in F27 to F30, populations were ahead of the best hand-wired creature in 6 of 40 worlds after 30,000 ticks. With 0.1 it was 22, and with 0.3 it was 18.
- **Scope:** changing 2 values gave 8, 23, and 24 at the matching sizes. No clear difference.
- **Learning:** 26, with noise of 0.033. Without learning but with larger noise, populations were level with it from 10,000 ticks on (16 to 25 of 40). At 3,000 ticks learning was ahead of all of them (they won 4 to 13).

So learning's advantage in F27 and F29 came from comparing it with mutation that was too small. What remains is a faster start.

**Evidence:** strong that 0.033 was too small. Moderate that scope matters little and that learning has no lasting advantage: differences up to about 12 of 40 are within chance. Only for sparse wiring, and a world whose rules don't change.

## F32. Biases can learn if they do it about 100 times more slowly than weights

Status: holds | Date: 2026-12-28 | Source: `experiments/slow-biases`

Biases learned by the same rule as weights, at a share of their rate. For a creature living alone for 100,000 ticks:

- **At a share of 0.01,** it stopped trying to eat where there is no food (from 15% of ticks to 1% or 2%), which weights alone never achieved. It found as much food as with fixed biases, or more. If it started with bad biases, it averaged 38 meals per 1,000 ticks instead of 5 at a learning rate of 1, though 10 of 40 creatures still ate nothing.
- **At a share of 0.1 or more,** it was ruined, as in F30.

In evolving populations that passed on what they learned, shares of 0.01 to 0.1 made no clear difference (ahead of fixed biases in 13 to 21 of 40 worlds).

**Evidence:** strong for a creature alone. For populations, no sign of a gain, in one world whose rules don't change. Most of the gain takes over 20,000 ticks, and a creature lives about 55 between splits, so within one life it can't matter there.

## F33. Smaller, more frequent meals don't make learning within one life pay, but help learning that is passed on

Status: holds | Date: 2026-12-28 | Source: `experiments/meal-size`

The same energy came in pieces of 30, 15, or 10, which gave about 2, 7, and 14 meals per life.

- **Not passed on,** learning did nothing or did harm at every size. Learners were ahead of copies of themselves that don't learn in at most 13 of 40 worlds.
- **Passed on,** it was ahead of evolution without learning after 10,000 ticks in 24 of 40 worlds with meals of 30, 31 of 40 with meals of 15, and 17 of 23 with meals of 10. With meals of 10, 38 of 40 populations survived with it, and 24 without.

**Evidence:** strong that learning within one life doesn't pay here. Moderate that smaller meals help learning that is passed on: the world also changes in other ways, such as how much ground food covers. After 10,000 ticks only; F31 found that learning's lead with large meals fades.

## F34. Creatures come to eat a second food only where it nourishes them

Status: holds | Date: 2026-12-28 | Source: `experiments/two-foods`

Food B cost 15 energy, gave nothing, or gave 15 like food A, in worlds that were otherwise the same. From random networks, after 30,000 ticks, creatures chose to eat on squares with B 5% to 6% of the time where it was toxic or worthless, and 66% to 69% where it nourished. That is about as often as on an empty square and on A, in that order. So they ignore a useless food rather than specially refuse it.

Creatures raised with toxic B never won where B nourishes (0 of 73), and won 51 of 73 contests where it is toxic.

Learning that is passed on got there about three times sooner: where B was toxic, eating it fell to 7% after 10,000 ticks, against 17% without. By 30,000 ticks both were the same. It was also the only way to match the best hand-wired creature in the toxic world (21 of 39 against 7 of 34).

**Evidence:** strong that habits come to match what the food is worth, and that learning speeds it up. No sign that creatures use the smell of B to keep away from it. Each food has its own sense, which makes this an easy case.

## F35. When the toxic food depends on the place, creatures fit their own region and don't learn to handle both

Status: holds | Date: 2026-12-28 | Source: `experiments/toxic-regions`

In half of the world food A gave 15 energy and food B cost 5, and in the other half it was the reverse. Creatures couldn't sense which half they were in. With borders about 50 squares apart, after 30,000 ticks, creatures in populations with learning passed on chose to eat nourishing food 57% of the time and toxic food 16%. Moved to a new world with different regions, and without learning, the same creatures ate nourishing food 36% of the time and toxic food 25%.

- **Region size:** with borders every 50, 25, and 13 squares, 47, 37, and 24 of 60 populations with learning survived, against 57 of 60 when food B was toxic everywhere.
- **Learning against mutation alone:** at home, creatures with learning told the foods apart better. They won most contests in new worlds, except with borders every 13 squares (8 of 19).
- **Learning during a contest** made no clear difference: learners won 30 of 47, 18 of 33, and 7 of 16 against copies of themselves that stopped learning.
- **Larger mutations** (0.3 instead of 0.1) didn't help.

**Evidence:** strong that inherited networks fit one region and not both. Moderate that learning helps with borders every 25 squares or more. Weak for the smallest regions, where most populations died out.

## F36. A creature can be wired to remember a toxic bite, but the memory didn't beat simpler diets

Status: holds | Date: 2026-12-28 | Source: `experiments/remembered-bite`

In the world of F35, a creature wired by hand from today's kinds of neurons stopped eating a food after one toxic bite of it. The memory is a neuron that keeps itself on through a connection to itself. The whole circuit takes 9 hidden neurons, and evolved creatures have had 6.

- **Against a group in which half ate only food A and half only food B,** creatures with a memory never came out clearly ahead in worlds with regions. With a toxin that costs 15 energy they lost most contests (8 to 13 wins in 33 to 40).
- **Against creatures that eat both foods,** a memory that fades won 29 of 39 with a toxin that costs 15 and borders 50 squares apart. It won 3 of 39 with a toxin that costs 5 and borders 13 squares apart.
- **Forgetting:** with a toxin that costs 5, a memory that fades after about 55 ticks beat a permanent one in 25 of 40, 27 of 39, and 28 of 37 worlds as borders got closer together.
- **Against evolved creatures** in worlds with regions, the creature with a fading memory won 67 of 75 contests. That may be because it moves and eats better in general, not because it remembers.

**Evidence:** strong that these neurons can hold a memory. Strong that this memory gives no large advantage here. The likely reason, not tested, is that a split erases it, and creatures split after about 7 meals.

## F37. Larger random networks adapted more slowly, with or without learning

Status: holds | Date: 2026-12-28 | Source: `experiments/network-size`

Populations started from random networks with 6, 24, or 96 hidden neurons (about 40, 112, or 400 weights and biases), with 3 incoming connections per neuron at every size. Food B was toxic everywhere, or the foods traded energies by region as in F35.

- **Habits:** where food B was toxic everywhere, after 10,000 ticks of mutation alone, creatures with 6 hidden neurons chose to eat nourishing food 54% of the time and toxic food 14%. Creatures with 96 hidden neurons ate nourishing food 45% of the time and toxic food 37%. With learning passed on, the figures were 71% and 5% with 6 hidden neurons, and 50% and 29% with 96.
- **Size in contests:** in that world, creatures with 96 hidden neurons beat creatures with 6 in 8 of 39 contests after mutation alone, and in 4 of 39 after learning.
- **Learning against mutation:** in that world, learning won 29 of 39, 27 of 39, and 29 of 39 contests with 6, 24, and 96 hidden neurons. So its lead did not grow with size. With regions, it had no clear lead over the usual mutation at any size.
- **Less noise per value in larger networks,** so that the total change stayed the same, made no clear difference (11 of 25 to 22 of 39).

**Evidence:** strong that these larger networks adapt more slowly over 10,000 ticks. The cause is open. Larger networks have more values to tune, but their senses are also diluted: an eat neuron hears a given food sense directly in 19% of random networks with 6 hidden neurons, and in 3% with 96. Neither task needs a large network, so this says nothing about what more neurons could be good for.

## F38. Creatures without hidden neurons did as well as creatures with 6

Status: holds | Date: 2026-12-28 | Source: `experiments/smaller-networks`

Populations started from random networks with 0, 1, 3, or 6 hidden neurons (about 16, 20, 28, or 40 weights and biases), in the two worlds of F37, for 30,000 ticks. With 0 hidden neurons, only the four action neurons are left, connected to the senses and to each other.

- **Habits:** where food B was toxic everywhere, after 30,000 ticks of mutation alone, creatures with 0 hidden neurons chose to eat nourishing food 71% of the time and toxic food 6%. Creatures with 6 hidden neurons ate nourishing food 66% of the time and toxic food 7%.
- **Contests:** in that world, after 30,000 ticks, creatures with 0 hidden neurons beat creatures with 6 in 22 of 38 contests after mutation alone, and in 16 of 39 after learning. Both are within chance.
- **Fewer neurons gave no clear gain either.** The largest lead over 6 hidden neurons was 24 of 32, for 1 hidden neuron with learning in worlds with regions. That is one of 48 comparisons, so it is weak evidence.

**Evidence:** strong that 6 hidden neurons gave no large advantage in these worlds. Together with F37, size cost nothing up to 6 hidden neurons, and slowed adaptation at 24 and above. This gives a test for a new world: if it rewards more complex behavior, creatures with hidden neurons should beat creatures without.

## F39. Creatures come to attack each other when `advantage` is 0, and hidden neurons still don't pay

Status: holds | Date: 2026-12-28 | Source: `experiments/eating-each-other`

A creature that tries to eat off food attacks the creature ahead. An attack costs 5 energy, and a success gives two thirds of the victim's. How much more energy than its victim an attacker needs to succeed half of the time (`advantage`) was 50, 25, or 0. Populations started from random networks with 0 or 6 hidden neurons.

- **With an `advantage` of 0,** after 30,000 ticks, creatures with learning and 0 hidden neurons tried to eat 47% of the time when off food with a creature ahead, and 4% of the time with nobody ahead. Prey gave them 13% of their energy. Their populations averaged 190 creatures, against 263 without attacks.
- **With an `advantage` of 25 or 50,** 22% and 8% to 10% of attacks succeeded. Creatures of every kind tried to eat with a creature ahead at most 8% of the time, about as often as with nobody ahead or less.
- **Rich creatures didn't attack more than poor ones,** though they succeed more often. Siblings were attacked as often as others.
- **Hidden neurons:** creatures with 6 won 104 of 318 contests against creatures with 0, over all eight cases, including without attacks. They were behind in each of them.
- **Attackers against creatures raised without attacks,** in a world with an `advantage` of 0: 24 of 39, 29 of 40, 21 of 39, and 22 of 40. In a world without attacks they won 11 to 18 of about 40.

**Evidence:** strong that attacking on purpose emerges where it pays, and not where it doesn't. Strong that 6 hidden neurons gave no advantage here, and moderate that they are a handicap (F38 saw no clear difference, in other worlds and with other senses). Weak that attacking helps in contests.

## F40. Attacking only when rich pays if `advantage` is 25, though evolution didn't find it

Status: holds | Date: 2026-12-29 | Source: `experiments/attack-when-rich`

Creatures wired by hand, in the world of F39, attacked a creature ahead of them never, always, or only above 30, 45, 60, or 75 energy. Contests lasted 5,000 ticks, in 40 worlds each.

- **With an `advantage` of 25, which is how much more energy than its victim an attacker needs to succeed half of the time,** creatures that attack only above 45, 60, or 75 energy won all 40 contests against creatures that never attack, and all 40 against creatures that always do. Creatures that always attack lost all 40 to creatures that never do.
- **With an `advantage` of 0,** creatures that always attack won all 40 against creatures that never do. Attacking only above 30 energy made no clear difference to that (22 of 40), and a higher threshold lost.
- **With an `advantage` of 50,** only attacking above 75 energy beat never attacking (32 of 40).

**Evidence:** strong that combining two senses, energy and a creature ahead, pays with an `advantage` of 25. In F39 no population came to do it. A possible reason, not tested, is that evolution would have to pass through "always attack", which is harmful with an `advantage` of 25. With an `advantage` of 0 that step pays, but the next one gains nothing.

## F41. Evolution rarely finds attacking only when rich, even where each step towards it pays

Status: holds | Date: 2026-12-29 | Source: `experiments/steps-to-attacking-when-rich`, at `1331543`

The world of F39 and F40, with an `advantage` between 0 and 25. `advantage` is how much more energy than its victim an attacker needs to succeed half of the time.

- **Hand-wired creatures, 100 of each side:** with an `advantage` of 15, creatures that always attack won all 40 contests against creatures that never do, and creatures that attack only above 45 energy won 37 of 40 against creatures that always do. So each step pays there.
- **Hand-wired creatures that start rare, 10 among 190:** with an `advantage` of 15, the share of creatures that always attack grew in 20 of 40 worlds among creatures that never do. The share of creatures that attack above 45 grew in 8 of 40 among creatures that always attack. By chance alone it would grow in 8 of 40.
- **Evolved creatures, after 100,000 ticks:** with an `advantage` of 0, 5, 10, 15, and 25, creatures off food with a creature ahead tried to eat 60%, 39%, 13%, 3%, and 1% of the time after mutation alone, and about the same with learning. With nobody ahead they did so at most 4% of the time.
- **Attacking more when rich:** in 3 of 395 evolved populations, creatures with 60 to 80 energy attacked at least twice as often as creatures with 20 to 40, and at least 10 percentage points more often. Two were in worlds with an `advantage` of 10, and one with 15. All three evolved by mutation alone.
- **F39's statement on rich and poor creatures was checked,** because its measurement left out creatures that split in the same tick. Measured correctly, rich and poor creatures still attacked about equally often with an `advantage` of 0: 30% and 31% after 30,000 ticks of mutation, and 47% and 47% with learning.

**Evidence:** strong that this behavior can evolve, since the wiring for it was common in all three populations, and strong that it seldom does. It was not the lack of paying steps alone that kept evolution from finding it, as F40 suggested. What does is not known. One candidate is that weak tendencies to attack, from which evolution starts, don't pay.

## F42. Weak tendencies to attack pay for rare hand-wired creatures

Status: holds | Date: 2026-12-29 | Source: `experiments/weak-attackers`, at `1a8c964`

10 creatures that attack a creature ahead some of the time, whatever their energy, started among 190 that never attack. All were wired by hand, in the world of F39 to F41, without mutation. Shares are averages over 200 worlds after 5,000 ticks, and start at 5%. The standard error is at most 3 percentage points.

- **With an `advantage` of 15,** the descendants of creatures that attack 6% of the time made up 16% of the population. Those of creatures that attack 32% of the time made up 42%, and those of creatures that always attack 35%.
- **With an `advantage` of 0, 5, and 10,** the descendants of creatures that attack 6% of the time made up 54%, 40%, and 29%.
- **With an `advantage` of 20,** creatures that attack 57% of the time or more nearly always died out, and those that attack 6% ended at 8%.
- **By chance alone,** 10 creatures that never attack also ended at 5%, and were gone in 139 of 200 worlds.

**Evidence:** strong that there is no gap to jump over with an `advantage` of 15 or less. This rules out the candidate named in F41, that weak tendencies to attack don't pay, at least among hand-wired creatures. Why evolved populations hardly attack with an `advantage` of 15 is still not known.

## F43. With an `advantage` of 15, attacking doesn't pay among evolved creatures, so evolution didn't miss it

Status: holds | Date: 2026-12-29 | Source: `experiments/added-attack`, at `e479e7c`

40 populations evolved for 100,000 ticks with an `advantage` of 15. In the 37 that hardly attacked, 10 creatures got a stronger connection from "creature ahead" to eating, and started among 190 unchanged ones from the same population. Shares are averages after 5,000 ticks, and start at 5%.

- **With an `advantage` of 15,** changed creatures that attack 6%, 14%, 40%, and 63% of the time ended at 5.3%, 5.1%, 3.4%, and 1.7%. Unchanged creatures ended at 4.8%. The standard error is at most 0.6 percentage points.
- **With an `advantage` of 0,** creatures changed in the same ways attacked 11%, 26%, 53%, and 76% of the time, and ended at 12%, 25%, 49%, and 58%.

**Evidence:** strong that attacking pays less among evolved creatures than among the hand-wired ones of F42, and that this is why it stays rare with an `advantage` of 15. **What pays among hand-wired creatures can fail to pay among evolved ones,** so test a behavior among evolved creatures before asking why evolution didn't find it. That also limits what F40 to F42 say about evolution. Why the two differ is not known.

## F44. Signals nearly disappear, because they cost energy and don't pay the sender

Status: holds | Date: 2026-12-29 | Source: `experiments/first-signals`, at `089a6cb`

Creatures smelled only when their signal neuron fired, at a cost of 0.1 energy per tick. 40 populations evolved for 200,000 ticks in each of three worlds: ordinary food, food partly in patches, and attacks with an `advantage` of 0. As many evolved in the same worlds without the sense for signals.

- **Where signals could be sensed,** 100 of 118 populations signaled less than 1% of the time at the end, and 9 at least 10% of the time.
- **Where they couldn't,** 102 of 119 signaled less than 1% of the time, and 6 at least 10%.
- **Copies that can't sense signals** ended with 49%, 47%, and 51% of the living in contests with unchanged creatures, in the order of the worlds above. None differs from half by 3 standard errors, the limit set beforehand.
- **In the 9 populations that still signaled often,** copies that never signal ended with 87% of the living. Copies that can't sense signals ended with 37% (standard error 5 percentage points).

**Evidence:** strong that signaling at this cost fades, and that its cost is enough to explain it, since it fades about equally when nobody can sense it. Weak, from a split made afterwards, that creatures which can sense signals gain from them when there are some. If so, the receivers gain and the senders pay. Not tested: signals that cost nothing.

## F45. Evolved creatures use the smell of others to tell where they are, except when food comes mostly in patches

Status: holds | Date: 2026-12-30 | Source: `experiments/smell-of-others`, at `8dc7a3d`

All creatures smelled all the time, at no cost. 40 populations evolved for 200,000 ticks in each of four worlds. Then copies that got a constant amount in place of the smell competed with unchanged creatures for 5,000 ticks. A share of 50% of the living means no difference.

- **With ordinary food,** the copies ended with 22% of the living (standard error 2 percentage points).
- **With some of the food in patches,** they ended with 33% (2 points).
- **With attacks at an `advantage` of 0,** they ended with 35% (3 points).
- **With food mostly in patches,** they ended with 51% (2 points), which is no clear difference.
- **Alone,** copies without the smell had populations of the same size as unchanged creatures, within 0.5%.

**Evidence:** strong that the information helps a creature compete in the first three worlds. The copies kept the push that a steady smell gives newborn creatures, and did no better than copies with no smell at all. Weak, from the evolved weights only, that creatures steer toward others by turning when the smell fades. Not known: why being near others helps, and why it doesn't with mostly patches.

**For F44:** its copies that can't sense signals also lost that push, so its hint that creatures gain from sensing signals could have either cause. Its main conclusion doesn't rest on those copies.

## F46. Creatures with graded neuron outputs compete at least as well as those with on/off neurons

Status: holds | Date: 2026-12-30 | Source: `experiments/graded-outputs`, at `0837955`

An on/off neuron puts out 1 with chance `p`, or else 0, and the action with the most votes is taken. A graded neuron puts out `p` itself, and an action is picked by a softmax. 40 populations of each kind evolved for 100,000 ticks from random networks, without learning, in each of two worlds. Then 100 creatures of each kind shared a world for 5,000 ticks.

- **In the default world,** graded creatures ended with 78% of the living (standard error 6 percentage points).
- **In the sparse world,** they ended with 68% (6 points). That is just under the limit of 3 standard errors set beforehand, so it is not a clear difference.
- **On food,** graded creatures tried to eat 89% and 91% of the time in the two worlds. On/off creatures tried 77% and 76% of the time.
- **Died out:** 12 and 4 of 40 graded populations, against 10 and 0 of 40 with on/off neurons.

**Evidence:** strong that graded neurons don't make creatures compete worse, and that they help in the default world. Weak on extinction: the difference is within chance, but one of up to about 30 percentage points in the default world, or 14 in the sparse one, could have been missed. Not tested: whether the outputs or the softmax help, and anything with learning. Earlier findings about networks come from on/off neurons.

## F47. Graded neurons can learn from the action taken, and do at least as well as on/off neurons that learn

Status: holds | Date: 2026-12-30 | Source: `experiments/graded-learning`, at `788ae32`

Each output neuron's trace compared whether its action was picked with the chance it had. Hidden neurons didn't learn.

- **Alone for 20,000 ticks,** graded creatures that had to learn to eat and to follow smell ended with 108 meals per 1,000 ticks, and on/off ones with 67. Before learning they found 6 and 9.
- **In the sparse world,** populations evolved with learning passed on. Then 100 graded creatures met 100 on/off ones, without learning or mutation. After 3,000, 10,000, and 50,000 ticks of evolving, the graded ones ended with 81%, 83%, and 83% of the living (standard error 5 percentage points).
- **Where the toxic food depends on the place** (as in F35), they ended with 70%, 72%, and 66% (6 points). The last is not a clear difference by the limit of 3 standard errors.
- **Died out:** 1 of 40 graded populations in the sparse world and 15 of 40 in the other, against 0 and 8 with on/off neurons.

**Evidence:** strong that the new rule works, and that graded creatures do at least as well. The neurons, the rule, and the learning rate changed together, so which one helps is open. Open too whether graded populations die out more often early on. The differences here and in F46 are within chance one by one, but lean the same way, and only surviving populations could compete.

## F48. With graded neurons, learning that is passed on gave a lasting advantage in the sparse world

Status: holds | Date: 2026-12-30 | Source: `experiments/graded-learning`, at `788ae32`

In the same experiment, graded populations that learned and passed it on met graded ones that evolved without learning. Mutation was the same, with noise of 0.1 on weights and biases. Learning was off in the contests.

- **In the sparse world,** those that had learned ended with 88% of the living after 3,000 ticks of evolving, 92% after 10,000, and 79% after 50,000 (standard errors 3 to 6 percentage points).
- **Where the toxic food depends on the place,** they ended with 65%, 61%, and 61% (7 to 8 points), which is no clear difference. Only 25 and 19 of 40 populations survived.

**Evidence:** strong that inheriting what was learned helps in the sparse world for at least 50,000 ticks. In F31, with on/off neurons and mutation of this size, learning gave only a faster start. The lead may still be shrinking at 50,000 ticks. Not tested: whether learning helps by its direction or by adding variation (F28), whether larger mutations would do as well, and learning that isn't passed on.

## F49. Random populations with graded neurons die out more often early on than those with on/off neurons

Status: holds | Date: 2026-12-30 | Source: `experiments/graded-extinction`, at `13c669f`

400 random populations of each kind ran for 5,000 ticks without learning, in the default and the sparse world. This settles what F46 and F47 left open.

- **In the default world,** 169 of 400 graded populations died out, and 122 of 400 with on/off neurons (a difference of 11.7 percentage points, standard error 3.4).
- **In the sparse world,** 43 of 400 graded populations died out, and 3 of 400 with on/off neurons (10.0 points, standard error 1.6).
- **At first, graded creatures ate less.** On food, they tried to eat 6% and 7% of the time over the first 100 ticks, against 15% and 17%. Populations that ate less at first died out more often.

**Evidence:** strong that more of them die out. Moderate for the cause: random scores are far apart, so a softmax makes most random creatures nearly always eat on food or nearly never, and fewer of them can live. That fits the numbers but wasn't tested. It concerns random starting networks only: evolved graded creatures compete better (F46).

## F50. Starting with half the spread of weights and biases keeps graded populations alive in the sparse world, but helps little in the default one

Status: holds | Date: 2026-12-30 | Source: `experiments/graded-start`, at `7fe9097`

The test of F49 with new seeds, but the weights and biases of graded creatures started with a standard deviation of 0.5 instead of 1.

- **In the sparse world,** 4 of 400 graded populations died out within 5,000 ticks, and none of 400 with on/off neurons. With the full spread, 43 graded ones had died out (F49).
- **In the default world,** 162 of 400 graded populations died out, and 126 of 400 with on/off neurons: 9.0 percentage points more, with a standard error of 3.4. With the full spread, 169 graded ones had died out.

**Evidence:** strong that the smaller spread helps in the sparse world, which supports the cause named in F49. In the default world, the difference is within the limit of 3 standard errors set beforehand, but at 2.7 graded populations probably still die out somewhat more. By that limit, on/off neurons were removed, and 0.5 became the default. Not tested: how the smaller spread affects evolved creatures.

## F51. Hidden neurons still gave no clear advantage when neurons output a number from 0 to 1

Status: holds | Date: 2026-12-30 | Source: `experiments/hidden-neurons`, at `7ea83dc`

F38 repeated with the new neurons, and more contests. Populations started from random networks with 6 or 0 hidden neurons, in the two worlds of F38, 60 of each for 50,000 ticks. Then 100 creatures of each size shared a world for 3,000 ticks, without mutation or learning.

- **Where food B was toxic everywhere,** creatures with 6 hidden neurons ended with 49% of the living after evolving by mutation alone, and 41% after learning too (standard errors 5 percentage points).
- **Where the toxic food depended on the place,** they ended with 48% (5 points) and 45% (4 points).
- **Survival:** in that second world with learning, 44 of 60 populations with 6 hidden neurons were alive after 50,000 ticks, and 54 of 60 with none.

**Evidence:** strong that 6 hidden neurons gave no large advantage in these worlds, so the randomness of the old neurons was not what made them useless in F38. Weak that they cost a little: all shares are at or below half, but none by the limit of 3 standard errors set beforehand. Not tested: worlds that ask for more than these do, and hidden neurons that learn.

## F52. ReLU and sigmoid neurons did about equally well where hidden neurons don't pay

Status: holds | Date: 2026-12-30 | Source: `experiments/relu`, at `5919b2b`

A ReLU outputs `max(0, x)`, up to 10, where `x` is a neuron's total and bias, less what it is used to. The chance of an action follows from `x` with either function, so they differ only in what neurons pass on to each other. 60 populations of each kind evolved for 50,000 ticks with learning that is passed on, in the two worlds of F51. Then 100 creatures of each kind shared a world for 3,000 ticks, without mutation or learning.

- **Against sigmoids with 6 hidden neurons,** creatures with ReLUs and 6 hidden neurons ended with 56% of the living where food B was toxic everywhere (standard error 5 percentage points), and 45% where the toxic food depended on the place (4 points).
- **Against sigmoids without hidden neurons,** they ended with 49% (5 points) and 41% (4 points).

**Evidence:** strong that ReLUs bring no large advantage in these worlds, and that hidden neurons don't pay with them either. None of the differences reaches the limit of 3 standard errors set beforehand, so the sigmoid stays the default. It says little about ReLUs in general, because signals between neurons hardly matter in these worlds. The ReLU stays an option until a world is found in which hidden neurons pay.

## F53. Combining two senses can pay a lot, but an action neuron can do the work of a hidden one

Status: holds | Date: 2026-12-30 | Source: `experiments/ground-and-food`, at `e16a29f`

The ground decides which of two foods gives 15 energy and which costs 15, and creatures sense both the food and the ground. No single neuron can eat exactly the good food. Creatures were wired by hand and shared worlds for 3,000 ticks, 40 worlds for each pair and each of four patch sizes.

- **Creatures that combined the two senses** ended with 98% to 100% of the living against those that didn't.
- **Hidden neurons weren't needed for it.** In one creature the neuron for turning right sent the signal instead of a hidden neuron. Against it, the same creature with a hidden neuron ended with 45% to 50% (standard error 6 percentage points).
- **How that works:** action neurons send signals too, and only the most strongly driven action is likely to be taken. So an action neuron can carry a signal without its action being taken.

**Evidence:** strong that this world rewards combining senses, and that hidden neurons aren't needed for one combination. This is a likely reason for F38 and F51 as well: creatures without hidden neurons still have neurons that can pass on signals. Not tested: whether evolution finds the combination, with or without hidden neurons, and tasks that need more signals at once than there are spare action neurons.

## F54. Evolution didn't find creatures that combine food and ground, with or without hidden neurons

Status: holds | Date: 2026-12-30 | Source: `experiments/finding-combinations`, at `5d6be31`

In the world of F53, 120 populations with 0 and 120 with 6 hidden neurons started from random networks, at each of two patch sizes. They evolved by mutation and learning that is passed on. Copies of 10 creatures from each living population were then tested by themselves.

- **After 100,000 ticks, none of the 2,140 creatures tested combined the two senses.** They came from 214 living populations. Their best score was 0.06. A creature had to score above 0.25 to count, and two creatures wired by hand to combine the senses scored 0.36 to 0.50.
- **Most creatures ate one food whatever the ground.** In the larger patches, creatures with 0 hidden neurons ate food A 52% of the time where it was good and 44% where it was bad.
- **Hidden neurons:** in shared worlds, creatures with 6 ended with 43% (standard error 9 percentage points) against creatures with 0 in the smaller patches, and 43% (3) in the larger. Neither is a clear difference by the limit of 3 standard errors.
- **Seen afterwards:** after 100,000 ticks in the larger patches, 69 of 120 populations with 6 hidden neurons were alive, against 93 of 120 with 0.

**Evidence:** strong that evolution seldom or never gets there within 100,000 ticks in this world, though creatures that do so by hand wiring beat other hand-wired creatures nearly always. It resembles F41. Weak that hidden neurons make early extinction more likely, because that comparison wasn't planned. Why evolution fails is not tested. Either the combination doesn't spread when it is rare among evolved creatures, or mutation seldom produces it.
