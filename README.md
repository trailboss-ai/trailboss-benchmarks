# Trailboss benchmarks

Benchmarks of [Trailboss](https://github.com/trailboss-ai/trailboss), the fleet manager for coding agents, that anyone can repeat and check: the sessions, the steps to index and query them and the checks of the answers are here, and the work is done by released Trailboss binaries.

[RESULTS.md](RESULTS.md) has the figures of every run published so far, each with the settings to repeat it.

## The herd profile

[`herd/SPEC.md`](herd/SPEC.md) defines a home of Claude Code and Codex sessions, a year of them, in the agents' own file formats. Every byte follows from a seed by integer arithmetic, so any machine writes the same home, and nothing needs downloading. `herd` is that definition as a small Rust program with no dependencies:

```sh
cargo build --release --manifest-path herd/Cargo.toml
herd/target/release/herd write /tmp/home --sessions 10000   # 10,000 sessions under /tmp/home
herd/target/release/herd totals --sessions 10000            # what they hold
```

[`herd/run.sh`](herd/run.sh) runs the benchmark with a released `trailboss` (`TRAILBOSS_BIN`), in a home of its own, never yours, and measures Trailboss only from outside, as any user could: wall time and peak resident memory (`/usr/bin/time`), and the size of folders on disk (`du`):

1. the home written: `SESSIONS` sessions, one generator per core;
2. the index: `trailboss scan` from nothing, then after `ADD` more sessions, then with nothing new, each with its time, its peak memory and the index's size;
3. the everyday commands, each asked `RUNS` times, their median and worst time and their peak memory: `sessions` (the default page, a thousand rows, filtered by folder), `search` (a common word, the rare one), `usage` (by day, model, project, session), `insights`, `thread` of one session, and `statusline`;
4. the answers checked against the seed (`herd totals`): every session listed, per agent; the replies and the four token counts of `usage --by all`; and the sessions `search` finds with the rare word. It fails if any differs.

```sh
TRAILBOSS_BIN=/path/to/trailboss SESSIONS=100000 herd/run.sh
```

Its log opens with the release's version, the settings, the machine, this repository's commit (`-dirty` if the tree had changes) and the binary's sha256, so each result names exactly what made it.

A run writes gigabytes (the home, then the index), so on your own machine `WORK` must be on a tmpfs, to spare the disk: it defaults to `/dev/shm/herd`, and `run.sh` refuses a folder that isn't on one. Only the workflow's runner, thrown away after, uses its disk.

| Figure | Settings |
|---|---|
| A year of sessions: indexing, the commands, the checks | `SESSIONS=10000` (the defaults otherwise) |
| The same at ten times as many | `SESSIONS=100000` |

The `herd` workflow runs it on GitHub's runners with a published release (Actions → herd → Run workflow, or `gh workflow run herd.yml -f release=vX.Y.Z -f sessions=10000`), and each release starts its own runs.

## What's measured, and what isn't

Only what a user runs: commands, their output and the files they leave. Not `live`, `watch` or anything else that depends on the agents and terminals running on the machine, and nothing that reaches the network (`quota`, `stats`, `prices --refresh`).
