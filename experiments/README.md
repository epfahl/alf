# Experiments

The conclusions are collected in `FINDINGS.md`.

One folder per question:

| File | Contents |
|---|---|
| `main.rs` | The program. All seeds are fixed, so it gives the same results every time. Missing if retired (see below) |
| `setup.json` | The commit it ran on, and everything it varied |
| `results.jsonl` | One line per result, for every seed |
| `notes.md` | What the results show |

Run one with `cargo run --release --bin <folder>`. It overwrites its `setup.json` and `results.jsonl`, and prints a summary.

Experiments start from `smell-config.json`, the default world of 2026-12-27, so that changes to the defaults don't alter their results. A new experiment should likewise use a saved configuration.

## Retired experiments

A folder without a `main.rs` holds an experiment whose program relied on something since removed from the code, such as weights of -1 and 1. Its notes, setup, and results are still here, and the findings still refer to it. To see or repeat the program, use the commit in its `setup.json`:

```
git show <commit>:experiments/<folder>/main.rs
```

`fatigue-limit` was called `stamina-limit` at its commit. The code then stored stamina, which is `10 - fatigue`, so the recorded results of `fatigue-limit`, `hand-wired-pacing`, and `evolved-pacing` use that name.

## Repeating a recorded result exactly

Use the commit in `setup.json`. The current programs test the same thing, but single worlds can come out differently, because a change in the code can change which random numbers are drawn. For example, `attack-when-rich` was recorded with an option for weights of -1 and 1, which drew no random numbers for changes in weights. Since that option was removed, its contests have the same winners, with slightly different counts.

## Terms used in the notes

- **Population:** all creatures in one world, started from one seed.
- **Shared world:** a fresh world given 100 creatures from each of two evolved populations. One kind is **ahead** if more than half of the creatures alive at the end descend from it. Two equal kinds would each be ahead about half the time. With 40 worlds, chance alone often gives anything from 14 to 26.
- **Weight of a connection:** +1 or -1 in the experiments up to `keeping-smell`, and any number in most later ones. The input's value times the weight is added to the receiving neuron's total. A neuron fires with probability `1 / (1 + exp(-4 * (total + bias)))`.
