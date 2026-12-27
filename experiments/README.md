# Experiments

One folder per question:

| File | Contents |
|---|---|
| `main.rs` | The program. All seeds are fixed, so it gives the same results every time |
| `setup.json` | The commit it ran on, and everything it varied |
| `results.jsonl` | One line per result, for every seed |
| `notes.md` | What the results show |

Run one with `cargo run --release --bin <folder>`. It overwrites its `setup.json` and `results.jsonl`, and prints a summary.

Terms used in the notes:

- **Population:** all creatures in one world, started from one seed.
- **Shared world:** a fresh world given 100 creatures from each of two evolved populations. One kind is **ahead** if more than half of the creatures alive at the end descend from it. Two equal kinds would each be ahead about half the time. With 40 worlds, chance alone often gives anything from 14 to 26.
- **Weight of a connection:** +1 or -1. The input's value times the weight is added to the receiving neuron's total. A neuron fires with probability `1 / (1 + exp(-4 * (total + bias)))`.
