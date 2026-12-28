# Experiments

The conclusions are collected in `FINDINGS.md`.

One folder per question:

| File | Contents |
|---|---|
| `main.rs` | The program. All seeds are fixed, so it gives the same results every time |
| `setup.json` | The commit it ran on, and everything it varied |
| `results.jsonl` | One line per result, for every seed |
| `notes.md` | What the results show |

Run one with `cargo run --release --bin <folder>`. It overwrites its `setup.json` and `results.jsonl`, and prints a summary.

Most experiments start from `original-config.json`, the default world before fatigue, uneven ground, food decay, and old age became part of it, so that changes to the defaults don't alter their results. `old-age` starts from `uneven-config.json`, the default world with all of those except old age, and `worn-ground` from `aging-config.json`, which has old age too. `smell` starts from `smell-config.json`, which adds worn ground and smell. A new experiment should likewise use a saved configuration.

**Stamina and fatigue:** the code first stored stamina, which is `10 - fatigue`, and creatures could sense either one. It now uses only fatigue. The recorded results of `fatigue-limit` (then called `stamina-limit`), `hand-wired-pacing`, and `evolved-pacing` come from the earlier programs, and use the old names. To repeat them in full, check out the commit in `setup.json`. The current programs leave out the cases that sensed stamina, or write them in terms of fatigue. Running one replaces the recorded files.

Terms used in the notes:

- **Population:** all creatures in one world, started from one seed.
- **Shared world:** a fresh world given 100 creatures from each of two evolved populations. One kind is **ahead** if more than half of the creatures alive at the end descend from it. Two equal kinds would each be ahead about half the time. With 40 worlds, chance alone often gives anything from 14 to 26.
- **Weight of a connection:** +1 or -1 in the experiments up to `keeping-smell`, and any number in most later ones. The input's value times the weight is added to the receiving neuron's total. A neuron fires with probability `1 / (1 + exp(-4 * (total + bias)))`.
