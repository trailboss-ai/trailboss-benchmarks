# 0.7.13

Two runs of the herd profile with Trailboss 0.7.13 on GitHub's `ubuntu-24.04` runner (4 CPUs, 16 GB, Linux 7.0), started by the release, `RUNS=5`, at herd `2fd2aff`, with the release's static x86_64 binary, its archive checked against the release's `SHA256SUMS`, sha256 `2129503f43e1204d588c2d8336d91a7aa7b7089d7043cdc4f8434c3bafdaa727`:

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

<!-- table herd 0.7.13 -->
| | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | `ubuntu-24.04` | `ubuntu-24.04` |
| First index, peak memory | 10.5 s, 12 MB | 115 s, 28 MB |
| Index size | 157 MB | 1.6 GB |
| 1% more sessions | 0.33 s | 3.45 s |
| Nothing new | 0.24 s | 2.30 s |
| `sessions`, median / worst, peak | 0.52 s / 0.52 s, 16 MB | 5.57 s / 5.65 s, 29 MB |
| `sessions -n 1000`, median / worst, peak | 0.53 s / 0.54 s, 18 MB | 5.59 s / 5.67 s, 29 MB |
| `sessions --filter p007`, median / worst, peak | 0.51 s / 0.52 s, 16 MB | 5.46 s / 5.50 s, 28 MB |
| `search (common word)`, median / worst, peak | 0.27 s / 0.28 s, 14 MB | 2.74 s / 2.80 s, 29 MB |
| `search (rare word)`, median / worst, peak | 0.23 s / 0.24 s, 11 MB | 2.25 s / 2.30 s, 28 MB |
| `usage`, median / worst, peak | 0.55 s / 0.55 s, 15 MB | 5.80 s / 5.82 s, 29 MB |
| `usage --by model`, median / worst, peak | 0.46 s / 0.47 s, 15 MB | 4.87 s / 4.92 s, 29 MB |
| `usage --by project`, median / worst, peak | 0.47 s / 0.47 s, 15 MB | 4.99 s / 5.03 s, 29 MB |
| `usage --by session`, median / worst, peak | 0.52 s / 0.55 s, 21 MB | 5.56 s / 5.61 s, 95 MB |
| `insights`, median / worst, peak | 1.78 s / 1.81 s, 17 MB | 19.2 s / 19.2 s, 28 MB |
| `thread`, median / worst, peak | 0.23 s / 0.23 s, 11 MB | 2.28 s / 2.31 s, 28 MB |
| `statusline`, median / worst, peak | 0.00 s / 0.31 s, 12 MB | 0.00 s / 2.41 s, 28 MB |
| Every answer matched the seed | yes | yes |
<!-- end -->

### Change from 0.7.12

<!-- change herd 0.7.12 0.7.13 -->
Not comparable: the two runs don't name the same processor (`== cpu:` in each log), so a difference may be the machine, not the release. The figures are side by side, without percentages.

| 0.7.12 → 0.7.13 | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | `ubuntu-24.04` | `ubuntu-24.04` |
| Processor | not logged | not logged |
| First index | 18.1 s → 10.5 s | 184 s → 115 s |
| First index, peak memory | 16 MB → 12 MB | 53 MB → 28 MB |
| 1% more sessions | 0.45 s → 0.33 s | 4.22 s → 3.45 s |
| Nothing new | 0.24 s → 0.24 s | 2.17 s → 2.30 s |
| `sessions`, median | 0.47 s → 0.52 s | 4.31 s → 5.57 s |
| `sessions -n 1000`, median | 0.50 s → 0.53 s | 4.57 s → 5.59 s |
| `sessions --filter p007`, median | 0.46 s → 0.51 s | 4.57 s → 5.46 s |
| `search (common word)`, median | 0.30 s → 0.27 s | 2.82 s → 2.74 s |
| `search (rare word)`, median | 0.29 s → 0.23 s | 2.38 s → 2.25 s |
| `usage`, median | 0.48 s → 0.55 s | 4.53 s → 5.80 s |
| `usage --by model`, median | 0.46 s → 0.46 s | 4.03 s → 4.87 s |
| `usage --by project`, median | 0.42 s → 0.47 s | 3.93 s → 4.99 s |
| `usage --by session`, median | 0.47 s → 0.52 s | 4.40 s → 5.56 s |
| `insights`, median | 1.40 s → 1.78 s | 11.8 s → 19.2 s |
| `thread`, median | 0.23 s → 0.23 s | 2.14 s → 2.28 s |
| Commands, highest peak memory | 34 MB → 21 MB | 246 MB → 95 MB |
<!-- end -->

Every answer matched the seed in both. Peak memory is lower throughout: the first index of 100,000 sessions peaked at 28 MB, where 0.7.12 took 53 MB, and took 115 s instead of 184 s.

Some commands took longer than 0.7.12's run at 100,000 sessions (`sessions` 5.6 s against 4.3 s, `insights` 19.2 s against 11.8 s), while `search` and `thread` didn't. That's the runner, not the release: GitHub's runners of one label differ from run to run. Both releases on one desktop (24 CPUs, 64 GB, the work folder on a tmpfs, 100,000 sessions) gave the same or better for 0.7.13 on every command. Those two runs' logs weren't kept, so unlike every other figure here these can't be checked against an output; the next desktop run of both keeps its logs:

| | 0.7.12 | 0.7.13 |
|---|---|---|
| First index | 35.9 s, 45 MB | 32.0 s, 26 MB |
| `sessions` | 1.92 s, 41 MB | 1.92 s, 26 MB |
| `search` (common word) | 0.82 s | 0.79 s |
| `usage` | 2.03 s | 1.94 s |
| `usage --by session` | 2.02 s, 229 MB | 1.96 s, 95 MB |
| `insights` | 7.63 s, 43 MB | 7.55 s, 26 MB |
| `thread` | 0.60 s | 0.57 s |

Compare a release's runs with each other, or runs on the same machine.
