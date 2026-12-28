# Trailboss benchmarks

Benchmarks of [Trailboss](https://github.com/trailboss-ai/trailboss), the fleet manager for coding agents, that anyone can repeat and check: the sessions, the steps to index and query them and the checks of the answers are here, and the work is done by released Trailboss binaries.

[RESULTS.md](RESULTS.md) has the figures of every run published so far, each with the settings to repeat it.

## The herd profile

[`herd/SPEC.md`](herd/SPEC.md) defines a home of Claude Code and Codex sessions, a year of them, in the agents' own file formats. Every byte follows from a seed by integer arithmetic, so any machine writes the same home, and nothing needs downloading. `herd` is that definition as a small Rust program with no dependencies:

```sh
cargo build --release --manifest-path herd/Cargo.toml
herd/target/release/herd write /dev/shm/home --sessions 10000   # 10,000 sessions under /dev/shm/home
herd/target/release/herd totals --sessions 10000            # what they hold
```

## A run

[`herd/run.sh`](herd/run.sh) runs the benchmark with a released `trailboss`, in a home of its own, never yours (`HOME=$WORK/home`, the `XDG_*` folders unset), and measures Trailboss only from outside, as any user could: wall time and peak resident memory (`/usr/bin/time`), and the size of folders on disk (`du`). It builds `herd` first when `cargo` is there.

```sh
TRAILBOSS_BIN=/path/to/trailboss SESSIONS=100000 herd/run.sh
```

| Setting | What | Default |
|---|---|---|
| `TRAILBOSS_BIN` | the binary | `trailboss` on `PATH` |
| `SESSIONS` | sessions in the home before the first index | 10000 |
| `ADD` | sessions added before the second index | `SESSIONS / 100` |
| `RUNS` | times each command is asked | 5 |
| `SEED` | the seed | 1 |
| `PARTS` | generators writing the home at once | the CPU count |
| `WORK` | where the home goes; deleted first | `/dev/shm/herd` |

A run writes gigabytes (the home, then the index), so on your own machine `WORK` must be on a tmpfs, to spare the disk: `run.sh` refuses a folder that isn't on one. Only the workflow's runner, thrown away after, uses its disk.

What it does, in order, each step a part of its output (also kept in `WORK/run.log`):

1. **The header:** the release and its API version, the settings, the machine (CPUs, memory, kernel) and its processor, this repository's commit (`-dirty` if the tree had changes) and the binary's sha256, so each result names exactly what made it.
2. **The home:** sessions 0 to `SESSIONS - 1` written, with the size of the Claude Code and Codex folders and the time it took.
3. **`== index`:** `trailboss scan` from nothing; then sessions `SESSIONS` to `SESSIONS + ADD - 1` written and `scan` again; then `scan` with nothing new. Each with its time, its peak memory and the index's size.
4. **`== commands`:** each asked `RUNS` times, with its median and worst wall time and its worst peak memory:

   | Line | Command |
   |---|---|
   | `sessions` | `trailboss sessions` (the default page) |
   | `sessions -n 1000` | `trailboss sessions -n 1000` |
   | `sessions --filter p007` | `trailboss sessions --filter p007` (one project of 50) |
   | `search (common word)` | `trailboss search login` |
   | `search (rare word)` | `trailboss search quokka` |
   | `usage`, `usage --by model`, `--by project`, `--by session` | `trailboss usage` (by day), and by each of the others |
   | `insights` | `trailboss insights` |
   | `thread` | `trailboss thread <agent>:<id>` of the most recent session |
   | `statusline` | `trailboss statusline` |

   Every command first checks for new data, so the "nothing new" time is part of each.
5. **`== checks against the seed`:** `herd totals` of every session written, then Trailboss's answers: the number of sessions `sessions -n 1000000` lists, all and per agent; the replies and the four token counts of `usage --by all`; and the sessions `search quokka -n 100000` finds. Any difference is printed and the run fails; otherwise `every check passed`.

The figures we publish:

| Figure | Settings |
|---|---|
| A year of sessions: indexing, the commands, the checks | `SESSIONS=10000` (the defaults otherwise) |
| The same at ten times as many | `SESSIONS=100000` |

## The workflow

[`.github/workflows/herd.yml`](.github/workflows/herd.yml) runs `run.sh` on a GitHub runner with a published release. Start it from Actions → herd → Run workflow, or:

```sh
gh workflow run herd.yml -R trailboss-ai/trailboss-benchmarks -f release=v0.7.12 -f sessions=100000
```

| Input | What | Default |
|---|---|---|
| `release` | the release, a tag of [trailboss-ai/trailboss](https://github.com/trailboss-ai/trailboss/releases) | (required) |
| `sessions` | `SESSIONS` | 10000 |
| `add` | `ADD`; empty for `sessions / 100` | empty |
| `runs` | `RUNS` | 5 |
| `runner` | `ubuntu-24.04` or `ubuntu-24.04-arm` | `ubuntu-24.04` |

It downloads that release's Linux binary for the runner's architecture and its `SHA256SUMS` from the release page, refuses a binary whose checksum doesn't match, runs `run.sh` (stopped after two hours), and puts the whole output in the run's summary. Each Trailboss release starts two runs of its own, at 10,000 and 100,000 sessions, on `ubuntu-24.04`.

## Results

GitHub keeps a run's summary only for a while, so every run we publish is copied here: `results/<release>/` holds each run's whole output as it printed it (`herd-1e4.txt` for 10,000 sessions, `herd-1e5.txt` for 100,000) and a `README.md` that says where it ran (a GitHub runner, or which machine) and what stands out. Each release's page holds generated blocks around the text written by hand: its runs' table and its change from the release before. `python3 results/tables.py` writes them from the outputs, with [results/trends.md](results/trends.md) (each size, release by release) and the release list in [RESULTS.md](RESULTS.md); run it after adding a release's outputs. Every release's page has a `<!-- table herd RELEASE -->` block and, after the first, a `<!-- change herd PREVIOUS RELEASE -->` block. The change shows percentages only when both runs' logs name the same processor (`== cpu:`); otherwise it says they aren't comparable and sets the figures side by side. `--check` changes nothing and fails if a table isn't what the logs give or a page lacks a block, and Trailboss's own checks run it before a change is pushed.

## What's measured, and what isn't

Only what a user runs: commands, their output and the files they leave. Not `live`, `watch` or anything else that depends on the agents and terminals running on the machine, and nothing that reaches the network (`quota`, `stats`, `prices --refresh`).
