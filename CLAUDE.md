# alf

A small artificial-life world in Rust. Creatures with small random networks live on a grid, spend and gain energy, die, and split with mutation. There is no goal or score; we watch for what behavior emerges.

## Where things are

- `SPEC.md`: the rules of the world, what to record, the checks, and the questions version 1 should answer. It laid the initial groundwork and may be outgrown.
- `ARCHITECTURE.md`: crates, configuration, run output, the viewer, and build order.
- `experiments/`: what we have tested, one folder per question. Start with its `README.md`.
- `FINDINGS.md`: what the experiments have shown, as a numbered, append-only log. Check it before running something similar, and add to it after each experiment.
- `BACKLOG.md`: ideas for later, and experiments that didn't work out. Nothing in it is decided. Entries are numbered, dated, and append-only; follow the rules at its top, and refer to them as "backlog #4".

When a decision changes, update the file that covers it in the same change.

## Commands

- Test: `cargo test --release`
- Watch: `cargo run --release -p alf-ui` (or with a `run.json` and `--tick`). The Settings button changes any part of the configuration
- Run without a display: `cargo run --release -p alf-cli -- sweep` (or `run`, `compare`, `config`; add `--help` for options)
- Experiment: `cargo run --release --bin <folder in experiments>`

## Conventions

- The core question is whether complex behavior can emerge from simple building blocks. Add general mechanisms (kinds of neurons, ways to mutate, pressures from the world), not inputs or rules that hand creatures a behavior.
- Version 1 is built. Add later layers one at a time, only when asked, and test each in `experiments/`.
- Tunable numbers live in configuration structs passed as values, not in module constants. Each gets a row in the viewer's settings (`ui/src/settings.rs`).
- All randomness comes from the run's seed. Never loop over a `HashMap` or `HashSet` in the simulation.
- Every energy change goes through the one function that records its cause.
- Don't name neurons after behaviors.
- `core` has no graphics or file code. The viewer only reads the world. `ARCHITECTURE.md` lists its modules and what each must not know about.
- Remove an option once a finding settles it and nothing needs it. Retire the experiments that used it (see `experiments/README.md`).
- Conclusions come from a committed program in `experiments/`, never a throwaway script.
- Serialize with `serde`: JSON, or JSON Lines for growing files. No CSV.
