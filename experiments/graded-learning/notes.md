# How well does learning work with graded neurons, and what does it add?

**It works at least as well as with on/off neurons, so by the rule set beforehand it replaces the old rule. In the sparse world it also gave a lasting advantage over graded creatures that don't learn.** Where the toxic food depends on the place, learning showed no clear advantage.

The new rule compares whether a neuron's action was picked with the chance it had. The old one compares whether the neuron fired with its chance of firing. Only output neurons learn by the new rule. See `SPEC.md`.

## 1. Lab

40 creatures of each kind, each alone for 20,000 ticks, and never starving, splitting, aging, or mutating. The wiring is that of `learning-lab`. Meals per 1,000 ticks in the last 4,000 ticks, with the standard error:

| To learn | Neurons | Not learning | Rate 0.3 | Rate 1 | Rate 3 |
|---|---|---|---|---|---|
| eating | graded | 6.4 (0.5) | 31.0 (2.0) | 36.3 (1.8) | 30.6 (1.7) |
| eating | on/off | 8.9 (0.8) | 22.4 (2.2) | 21.1 (2.0) | 20.6 (2.2) |
| following smell | graded | 21.3 (1.8) | 80.5 (4.2) | 104.1 (4.2) | 107.4 (5.4) |
| following smell | on/off | 18.2 (1.5) | 55.1 (3.5) | 80.0 (3.5) | 76.9 (4.6) |
| both | graded | 6.4 (0.5) | 82.8 (3.6) | 106.3 (4.3) | 107.8 (4.5) |
| both | on/off | 8.9 (0.8) | 45.7 (2.8) | 67.0 (4.4) | 66.4 (5.1) |

Wired by hand to eat and to follow smell with weights of 1, graded creatures found 66.2 (3.2) and on/off ones 51.0 (3.3).

By the rule set beforehand, graded creatures used a rate of 3 in part 2, because it was best with both to learn. A rate of 1 did about equally well.

## 2. Populations

40 populations of each kind evolved for 50,000 ticks from random networks with 6 hidden neurons, half of the neurons adapting. Learned weights were passed on. On/off creatures learned at a rate of 1, as in earlier experiments.

- **Sparse:** following the smell of food pays.
- **Regions:** food A gives 15 energy and food B costs 5, and in half of the world it is the other way around. Borders are about 50 squares apart (F35).

Then 100 creatures of one kind met 100 of another for 5,000 ticks, without learning or mutation. Each population met up to 5 of the other kind. Share of the living that went to graded creatures that had learned, with the standard error. Bold: differs from 0.5 by more than 3 standard errors.

| World | Against | 3,000 ticks | 10,000 ticks | 50,000 ticks |
|---|---|---|---|---|
| Sparse | on/off, learning | **0.807 (0.049)** | **0.829 (0.045)** | **0.832 (0.048)** |
| Sparse | graded, not learning | **0.878 (0.044)** | **0.916 (0.030)** | **0.788 (0.055)** |
| Regions | on/off, learning | **0.703 (0.060)** | **0.715 (0.059)** | 0.661 (0.059) |
| Regions | graded, not learning | 0.648 (0.080) | 0.606 (0.074) | 0.610 (0.070) |

Populations of 40 that survived, and creatures at the end:

| Kind | Sparse | Regions |
|---|---|---|
| graded, learning | 39, 273 creatures | 25, 126 creatures |
| graded, not learning | 36, 263 creatures | 19, 120 creatures |
| on/off, learning | 40, 261 creatures | 32, 118 creatures |

## Limits

- **More graded populations may die out early.** With learning, 16 of 80 graded populations died out, against 8 of 80 with on/off neurons. In `graded-outputs` it was 16 and 10. Each difference is within chance, but all four worlds compared there and here point the same way or are nearly level. Nearly all of them died within the first 4,000 ticks.
- **Only survivors compete.** If more weak graded populations die out early, those left are a stronger selection. That could explain part of the lead in the regions world, but little of it in the sparse one, where nearly all survived.
- **The neurons and the rule changed together** in the comparison with on/off creatures. Graded neurons did well without learning too (F46).
- **Direction or variation?** Handing down learned weights also adds variation for selection to work on (F28). This wasn't separated here.
- **Different learning rates,** 3 for graded and 1 for on/off creatures.
