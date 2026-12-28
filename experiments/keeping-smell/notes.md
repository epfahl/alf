# Does mutation wear good networks down, or does evolution fail to reach them?

Populations evolved for 30,000 ticks (about 540 generations) in the sparse world, 40 seeds per setting. Some started as copies of the hand-wired smell follower of `smell-steps`, others at random. The hand-wired ones also had 6 unused hidden neurons and the usual senses, so mutation had as much to work on. "A third" means a third of the usual chance of redrawing connections (1%) and a third of the usual noise in biases (standard deviation 0.1).

Samples then met the original hand-wired creatures in fresh worlds for 5,000 ticks, without mutation. How often the evolved ones came out ahead, of 40. Against the smell follower, 20 means as good as the original:

| Start | Mutation | Against the smell follower at tick 3,000, 10,000, 30,000 | Against the wanderer at the same ticks |
|---|---|---|---|
| hand-wired | none (control) | 20, 20, 20 | 40, 40, 40 |
| hand-wired | a tenth | 20, 17, 17 | 37, 40, 38 |
| hand-wired | a third | 6, 10, 17 | 36, 33, 35 |
| hand-wired | usual | 0, 0, 5 | 21, 15, 21 |
| hand-wired | 3 times | 0, 0, 0 | 0, 1, 0 |
| hand-wired | usual for connections, none for biases | 7, 2, 5 | 35, 30, 32 |
| hand-wired | usual for biases, none for connections | 3, 0, 1 | 33, 31, 21 |
| random | a tenth | 0, 0, 0 | 0, 0, 3 |
| random | a third | 0, 0, 0 | 1, 1, 14 |
| random | usual | 0, 1, 2 | 0, 4, 10 |

Creatures might only be good in the settled worlds they evolved in. So in the 40 worlds of "random, usual", half of the creatures alive at the end were replaced, mutation was stopped, and the world ran for 5,000 more ticks. How often the replacements came out ahead:

| Replaced by | At home |
|---|---|
| themselves (control) | 17 of 40 |
| hand-wired wanderers | 24 of 40 |
| hand-wired smell followers | 39 of 40 |

- **The usual mutation wears good networks down.** Within 3,000 ticks, descendants of the smell follower never beat the original. Changes to connections and to biases each do this by themselves.
- **At a tenth of the usual rate they hold.** At a third they get worse at first, and are close to the original by the end.
- **Evolution also fails to reach good networks from random starts,** at any of these rates. With less mutation, less is lost but less is tried. Creatures were still improving at the end.
- **It isn't that evolved creatures are only good at home.** The smell follower took over there too. Against the wanderer they did somewhat better at home (ahead in 16 of 40 against 10 in fresh worlds), but that is within chance.

**Limits:** one kind of good network and one world. Neurons that adapt kept their rates, since rates only mutate with `network.adapting` on.
