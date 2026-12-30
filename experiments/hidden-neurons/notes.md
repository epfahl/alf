# Do hidden neurons pay, now that neurons output a number from 0 to 1?

**No clear gain, by the limit set beforehand, in either world, with or without learning.** This repeats the question of `smaller-networks` (F38), in which neurons output 1 or 0 at random.

Populations started from random networks with 6 or with 0 hidden neurons. With 0, only the four action neurons are left, connected to the senses and to each other. Food A gives 15 energy and food B costs 5, either everywhere, or traded in half of the squares with borders about 50 squares apart ("regions"). 60 populations of each size evolved for 50,000 ticks in each case, by mutation alone, or by mutation and learning that is passed on. Only output neurons learn.

## Contests

100 creatures of each size shared a new world for 3,000 ticks, without mutation or learning. Each surviving population met up to 10 of the other size. The share of the living that had 6 hidden neurons at the end, with the standard error in brackets:

| World | Way | Evolved for 10,000 ticks | 50,000 ticks |
|---|---|---|---|
| B toxic everywhere | mutation | 45% (5) | 49% (5) |
| B toxic everywhere | learning | 43% (4) | 41% (5) |
| Regions | mutation | 45% (5) | 48% (5) |
| Regions | learning | 41% (3) | 45% (4) |

The limit was 3 standard errors from 50% after 50,000 ticks. None of the four cases reaches 2.

## Habits after 50,000 ticks

How often creatures chose to eat when standing on nourishing food and on toxic food, over 500 ticks, and how many populations were alive:

| World | Way | 6 hidden: ate | Alive | 0 hidden: ate | Alive |
|---|---|---|---|---|---|
| B toxic everywhere | mutation | 85% / 1% | 55 of 60 | 91% / 1% | 55 of 60 |
| B toxic everywhere | learning | 96% / 1% | 59 of 60 | 96% / 0% | 60 of 60 |
| Regions | mutation | 72% / 13% | 33 of 60 | 77% / 15% | 41 of 60 |
| Regions | learning | 81% / 11% | 44 of 60 | 83% / 10% | 54 of 60 |

## What it shows

- **A large advantage of hidden neurons is ruled out.** A share 3 standard errors above the measured one would be 56% to 65%, depending on the case.
- **They may cost a little.** All eight shares are below 50%, and in regions fewer populations with 6 hidden neurons survived. Averaged over the four cases, the share after 50,000 ticks is 46%, 2 standard errors below 50%. This average was not planned beforehand, so it is a hint only.

**Limits:** only these two worlds, in which the senses say directly what is good to eat almost everywhere. Hidden neurons don't learn. Contests ran without learning, and only between populations that survived.
