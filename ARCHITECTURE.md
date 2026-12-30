# Architecture

`SPEC.md` defines the rules of the world. This file covers how the code is organized and how we run and view it.

Status: all four crates are built.

## Crates

A Cargo workspace with four crates.

| Folder | Package | Job | Depends on |
|---|---|---|---|
| `core/` | `alf-core` | The simulation: world, genomes, networks, energy, statistics | No graphics or file code |
| `cli/` | `alf-cli` | Large runs without a display; writes results to files | `alf-core` |
| `ui/` | `alf-ui` | The viewer | `alf-core`, `eframe` / `egui` |
| `experiments/` | `alf-experiments` | One program per question we test, with its results and notes. See `experiments/README.md` | `alf-core` |

The `alf-` prefix keeps the simulation crate from clashing with Rust's built-in `core`.

## Modules of `core`

| Module | Job | Knows nothing about |
|---|---|---|
| `world` | The creatures and everything between them: who is where, moving, attacking, dying, splitting. The order of events in a tick | How food grows, how a network decides |
| `ground` | Food, how fast it grows, worn ground, and the smell of food | Creatures |
| `creature` | One creature: its energy, fatigue, and descent, and what is recorded when it ends | Other creatures, the ground |
| `genome` | What is inherited, how it starts, and how it mutates | Networks, the world |
| `network` | A working network built from a genome: outputs, picking actions, and learning | What inputs and actions mean |
| `sense`, `action` | Tables of what a network can read and do, and which actions exclude each other | |
| `grid`, `smell`, `fertility`, `random` | The shape of the world, spreading smell, random fields, Gaussian draws | Everything above |
| `stats` | What is counted in a tick | |
| `config` | Every tunable number, in one file per topic, with its default and its checks | |

A creature's energy can only change through `Creature::change_energy`, which records the cause.

## Runs and repeatability

- A run is defined by its configuration and its seed.
- The same build, configuration, and seed give the same run in `cli` and `ui`.
- Use a fast, seedable generator: `Xoshiro256PlusPlus` from `rand_xoshiro`. We don't need cryptographic quality, or identical runs across library versions.
- The world owns its generator. Statistics and the viewer never draw from it.
- Energy is stored as `f64`. Repeated halving at splits eventually rounds, so the energy check in `SPEC.md` allows a tiny tolerance.

## Configuration

- Every number in `SPEC.md` that we may tune is a field of a configuration struct, not a module constant.
- One top-level `Config` holds smaller structs by topic: world, network, energy, splitting, mutation, learning. Functions take the part they need as an argument.
- `Default` gives the values in `SPEC.md`. All configuration structs derive `serde`'s `Serialize` and `Deserialize`.

## Commands of `cli`

| Command | Purpose |
|---|---|
| `alf run --name <name>` | Run one world and record everything. `--repeat <run.json>` repeats an earlier run |
| `alf sweep` | Run many seeds and print one line for each (question 1 in `SPEC.md`) |
| `alf compare` | Compare evolved and random creatures in fresh worlds (question 2) |
| `alf config` | Print the default configuration |

`sweep` and `compare` print results and write no files.

## Output of `alf run`

JSON throughout, written with `serde`. Files that grow during a run use JSON Lines (one JSON object per line), so they can be written as the run goes and read without loading the whole file.

Each run writes to its own folder under `runs/`, which git ignores:

| File | Contents |
|---|---|
| `run.json` | Configuration, seed, number of ticks, and the git commit of the code that ran it |
| `ticks.jsonl` | One line per tick: the per-tick numbers and action counts in `SPEC.md` |
| `creatures.jsonl` | One line per creature: id, parent, original ancestor, birth tick, end tick, how it ended (starved, died of age, or split), genome |
| `networks.jsonl` | For sampled creatures: shortest input-to-action paths, neuron and connection counts |

### What to commit

Raw output is not committed, because a run can be repeated from its `run.json`. Any conclusion we write down should come from a program in `experiments/`, committed before it runs, with its setup, a result for every seed, and notes. The conclusion itself goes in `FINDINGS.md`.

A code change can alter what a seed produces, so repeating an old run exactly means checking out the commit in its `run.json`. `cli` marks the run if there were uncommitted changes, since such a run may not be repeatable. `Cargo.lock` is committed, to fix library versions.

### Larger data

If the per-tick files get too large or slow to analyze, move them to Parquet, a compact column-based format suited to time series.

## Viewer

Built with `egui`, run through `eframe`. Most of the viewer is controls, charts, and inspection, which `egui` handles well, and the grid is small enough to draw simply. If we later need a much larger world, `eframe` can draw through `wgpu`, so custom GPU drawing can be added without starting over.

The viewer only reads the world. To look at a moment from a large run, give it that run's `run.json` and a tick; it runs to that point without drawing:

    cargo run --release -p alf-ui -- runs/<name>/run.json --tick 5000

Without a file it starts a new world. Its seed and every setting can be changed in the window, or given with `--seed` and `--config`. It shows the commit a run was recorded at, but doesn't check that the current code matches.

First version:
- Play, pause, single step, speed, and "go to tick".
- The grid, showing food and which way each creature faces. The ground is shaded by how fertile it is now, or by how strongly it smells of food. A soft glow marks a creature that signals. Rings mark only the selected creature and the one under the pointer. Creatures are colored by energy or by family. A family is at first everything descended from one starting creature. When only one is left, each creature alive at that tick founds a new family, so that the colors stay useful. The seven largest families get their own color; past three, some pairs look alike to color-blind viewers, so hovering names the family too.
- Click a creature to see its energy, ancestry, last action, and network, with neurons brighter the higher their output and definitions of each item. The network is sized to fit the space left below the facts. When it splits, the viewer follows one of the two successors.
- Settings: every number in the configuration, with its meaning, a reset to its default, and a switch for each optional part. Changes take effect at once before the first tick. Later they are a draft until the world is restarted, and a notice above the creature's details says that some are waiting. Settings can be saved, and opened from a saved file or a `run.json`. A new field in `Config` needs a row in `ui/src/settings.rs`.
- Charts of population and food over time, side by side above the creature's details on the right. Drag the dividers to resize.

The viewer's tests drive the real interface without a window. Set `ALF_SCREENSHOTS=<folder>` when running them to save pictures of it.

## Build order

1. `core`, with the three checks in `SPEC.md` as automated tests.
2. `cli`, then runs across many seeds to answer question 1 in `SPEC.md`.
3. `ui`.
