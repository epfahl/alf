# Do evolved creatures make use of signals?

**Mostly not. Signaling nearly disappears, whether or not others can sense it, because it costs energy.** In the few populations that still signal, there is a hint that sensing signals helps.

## Setup

With signals on, a creature smells only on ticks when its signal neuron fires. Each such tick costs 0.1 energy, on top of its other costs of 0.5 to 1.5. The neuron starts with random connections, like all others.

40 populations evolved for 200,000 ticks in each of three worlds: ordinary food (15 energy per piece), the same with some of the food in patches (100 squares, every 25 ticks on average, with ordinary growth cut to 80%), and attacks that pay (`advantage` 0). In a control, 40 more in each world evolved without the sense for signals.

Then 100 copies of the evolved creatures met 100 unchanged ones in 10 worlds per population, for 5,000 ticks without mutation:

- **Deaf** copies can't sense signals. Their neurons get the average amount they are used to instead.
- **Silent** copies never give off a signal and pay for none. Their signal neuron still drives other neurons.
- **Unchanged** copies show what chance does.

Decided beforehand: a kind counts as better or worse if its average share differs from 0.50 by more than 3 standard errors over populations.

## Signaling nearly disappears

A population's rate is the share of creature-ticks with a signal.

| World | Others can sense signals | Populations | Median rate | Rate below 1% | Rate of 10% or more |
|---|---|---|---|---|---|
| Ordinary food | yes | 40 | 0.2% | 29 | 4 |
| Ordinary food | no | 40 | 0.0% | 35 | 2 |
| Patches | yes | 39 | 0.0% | 35 | 3 |
| Patches | no | 39 | 0.1% | 32 | 4 |
| Attacks | yes | 39 | 0.0% | 36 | 2 |
| Attacks | no | 40 | 0.0% | 35 | 0 |

In all, 100 of 118 populations that can sense signals have a rate below 1%, and so do 102 of 119 that can't. So being sensed neither keeps signaling going nor makes it fade more. Its cost is enough to explain the decline.

## Copies against unchanged creatures

Average share of the living after 5,000 ticks, with the standard error.

| World | Others can sense signals | Unchanged | Deaf | Silent |
|---|---|---|---|---|
| Ordinary food | yes | 0.503 (0.016) | 0.489 (0.018) | 0.538 (0.022) |
| Patches | yes | 0.494 (0.016) | 0.465 (0.014) | 0.530 (0.023) |
| Attacks | yes | 0.502 (0.016) | 0.505 (0.014) | 0.532 (0.020) |
| Ordinary food | no | 0.489 (0.013) | | 0.516 (0.018) |
| Patches | no | 0.503 (0.014) | | **0.571 (0.022)** |
| Attacks | no | 0.520 (0.020) | | 0.510 (0.019) |

No kind of copy did worse by the rule. Only the silent copies in patches did better, and nobody there can sense signals, so what they gain is the energy they save.

Most of these populations hardly signal, so a copy has little to lose. That limits what the averages can show.

## The populations that still signal

This split was not planned, so it can only suggest things to test.

- **Silent copies win** in the 9 populations that signal at least 10% of the time and can sense signals: their share is 0.87 (0.04). In the 6 such populations that can't sense signals it is 0.82 (0.08). Signaling costs the sender about as much either way.
- **Deaf copies may lose.** In the same 9 populations their share is 0.37 (0.05), which is 2.8 standard errors below half. In one population that signals 73% of the time, it is 0.09. So creatures may use signals when there are some, though the senders gain nothing from it.
- Alone, silent populations in the ordinary and patches worlds with rates of 10% or more have about 5% more creatures than unchanged ones. So signaling doesn't help these populations as a whole either.

**Added 2026-12-30:** cutting the sense also takes away a push that neurons that adapt get early in life, so the loss of deaf copies need not come from the information. In `smell-of-others`, that push made no clear difference (F45), but it wasn't tested for signals.

## What this doesn't show

- What happens if signals cost nothing.
- Whether the smell of others helps when they can't turn it off. It does in most worlds (F45).
