# Do evolved creatures use the smell of others, when everyone smells all the time?

**Yes, in three of four worlds.** Copies that can't tell where others are did clearly worse than unchanged creatures with ordinary food, with some patches, and with attacks that pay. With food mostly in patches there was no clear difference.

## Setup

Every creature smells all the time, at no cost. A creature senses the smell of others within 10 squares, but not its own.

40 populations evolved for 200,000 ticks in each of four worlds, with 15 energy per piece of food:

- **Ordinary food.**
- **Some patches:** 100 squares fill with food every 25 ticks on average, and ordinary food grows at 80% of its usual rate.
- **Mostly patches:** the same every 8 ticks, and ordinary food grows at 25% of its usual rate. The total amount of food was not matched here.
- **Attacks:** ordinary food, and attacks that pay (`advantage` 0).

Then 100 altered copies of evolved creatures met 100 unchanged ones in 10 worlds per population, for 5,000 ticks without mutation. A kind counts as better or worse if its average share of the living differs from 0.50 by more than 3 standard errors over populations. That limit was set before the first run.

## Why there are several kinds of copies

The first run had only copies without any connections from the smell. They lose the information about where others are, but also something else: a neuron that adapts is used to nothing at birth, so even a steady smell pushes it until it gets used to the smell. That takes 50 ticks or more at the slowest rates, in a life of about 120 ticks.

Two later runs added other copies, on the same populations. All earlier numbers came out the same.

- **Constant:** gets the population's average smell all the time, in all neurons. It keeps the push early in life and loses only the information. This kind decides the question.
- **Cut where neurons don't adapt,** with the average given instead, and **cut where they adapt,** with nothing given.

## Results

Average share of the living after 5,000 ticks, with the standard error. Bold: worse by the rule.

| World | Populations | Constant | No smell | Cut, don't adapt | Cut, adapt | Unchanged |
|---|---|---|---|---|---|---|
| Ordinary food | 40 | **0.216 (0.019)** | **0.233 (0.017)** | **0.434 (0.020)** | **0.263 (0.024)** | 0.487 (0.014) |
| Some patches | 40 | **0.328 (0.022)** | **0.326 (0.019)** | 0.493 (0.013) | **0.352 (0.022)** | 0.499 (0.013) |
| Mostly patches | 34 | 0.506 (0.021) | 0.521 (0.022) | 0.543 (0.023) | 0.530 (0.023) | 0.508 (0.017) |
| Attacks | 39 | **0.349 (0.031)** | **0.401 (0.032)** | 0.464 (0.023) | **0.400 (0.032)** | 0.486 (0.020) |

- **The information is what counts.** Copies with a constant did no better than copies with no smell, so the push early in life doesn't explain the loss.
- **It works mostly through neurons that adapt,** which respond to changes in the smell.
- **It helps in competition only.** Alone, copies without the smell keep up populations of the same size (within 0.5%) in every world.

## How they may use it

With ordinary food, the average weight from the smell to neurons that adapt is -2.2 (0.5) for turning left and -1.9 (0.4) for turning right. With some patches the weights are similar. Such a neuron fires when the smell gets weaker. A creature would then go straight while the smell of others grows and turn when it fades, which steers it toward others. With mostly patches the same weights are -0.7 (0.3) and 0.0 (0.2).

This was read off the weights and not tested. What creatures do at different strengths of smell can't show it: copies without the smell behave almost the same there, because the smell goes along with other things, such as creatures ahead.

## What this doesn't show

- Why being near others helps. Food that grows better in some places than others would make others a sign of good ground, but that is a guess.
- Why it made no clear difference with mostly patches, where it was expected to matter most.
