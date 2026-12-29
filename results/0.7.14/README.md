# 0.7.14

Two runs of the herd profile with Trailboss 0.7.14 on GitHub's `ubuntu-24.04` runner (4 CPUs, 16 GB, Linux 7.0), started by the release, `RUNS=5`, at herd `1bfb348`, with the release's static x86_64 binary, its archive checked against the release's `SHA256SUMS`, sha256 `39808b7465da416c322a13ce8d3104d63f5f5d74ad30408cf75c1e18db277f19`. The two runs landed on different processors (AMD EPYC 9V74 at 10,000 sessions, 9V45 at 100,000), so compare each size only with a run on the same processor:

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

<!-- table herd 0.7.14 -->
| | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | `ubuntu-24.04`, AMD EPYC 9V74 80-Core Processor | `ubuntu-24.04`, AMD EPYC 9V45 96-Core Processor |
| First index, peak memory | 24.8 s, 12 MB | 136 s, 29 MB |
| Index size | 157 MB | 1.6 GB |
| 1% more sessions | 0.50 s | 3.13 s |
| Nothing new | 0.36 s | 1.72 s |
| `sessions`, median / worst, peak | 0.52 s / 0.59 s, 17 MB | 3.75 s / 4.02 s, 29 MB |
| `sessions -n 1000`, median / worst, peak | 0.68 s / 1.28 s, 18 MB | 3.73 s / 3.88 s, 29 MB |
| `sessions --filter p007`, median / worst, peak | 0.57 s / 1.50 s, 17 MB | 3.69 s / 3.81 s, 28 MB |
| `search (common word)`, median / worst, peak | 0.36 s / 0.36 s, 15 MB | 2.19 s / 2.41 s, 29 MB |
| `search (rare word)`, median / worst, peak | 0.39 s / 0.52 s, 12 MB | 1.82 s / 2.07 s, 28 MB |
| `usage`, median / worst, peak | 0.57 s / 0.82 s, 16 MB | 3.81 s / 3.93 s, 29 MB |
| `usage --by model`, median / worst, peak | 0.50 s / 0.84 s, 16 MB | 3.27 s / 3.32 s, 29 MB |
| `usage --by project`, median / worst, peak | 0.51 s / 0.61 s, 16 MB | 3.41 s / 3.52 s, 29 MB |
| `usage --by session`, median / worst, peak | 0.63 s / 0.97 s, 21 MB | 3.70 s / 3.80 s, 95 MB |
| `insights`, median / worst, peak | 1.60 s / 2.74 s, 18 MB | 11.4 s / 11.4 s, 29 MB |
| `thread`, median / worst, peak | 0.41 s / 0.85 s, 12 MB | 1.72 s / 1.83 s, 28 MB |
| `statusline`, median / worst, peak | 0.00 s / 0.95 s, 12 MB | 0.00 s / 1.86 s, 28 MB |
| Every answer matched the seed | yes | yes |
<!-- end -->

### Change from 0.7.13

<!-- change herd 0.7.13 0.7.14 -->
Not comparable: the two runs don't name the same processor (`== cpu:` in each log), so a difference may be the machine, not the release. The figures are side by side, without percentages.

| 0.7.13 → 0.7.14 | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | `ubuntu-24.04` → `ubuntu-24.04`, AMD EPYC 9V74 80-Core Processor | `ubuntu-24.04` → `ubuntu-24.04`, AMD EPYC 9V45 96-Core Processor |
| Processor | not logged → AMD EPYC 9V74 80-Core Processor | not logged → AMD EPYC 9V45 96-Core Processor |
| First index | 10.5 s → 24.8 s | 115 s → 136 s |
| First index, peak memory | 12 MB → 12 MB | 28 MB → 29 MB |
| 1% more sessions | 0.33 s → 0.50 s | 3.45 s → 3.13 s |
| Nothing new | 0.24 s → 0.36 s | 2.30 s → 1.72 s |
| `sessions`, median | 0.52 s → 0.52 s | 5.57 s → 3.75 s |
| `sessions -n 1000`, median | 0.53 s → 0.68 s | 5.59 s → 3.73 s |
| `sessions --filter p007`, median | 0.51 s → 0.57 s | 5.46 s → 3.69 s |
| `search (common word)`, median | 0.27 s → 0.36 s | 2.74 s → 2.19 s |
| `search (rare word)`, median | 0.23 s → 0.39 s | 2.25 s → 1.82 s |
| `usage`, median | 0.55 s → 0.57 s | 5.80 s → 3.81 s |
| `usage --by model`, median | 0.46 s → 0.50 s | 4.87 s → 3.27 s |
| `usage --by project`, median | 0.47 s → 0.51 s | 4.99 s → 3.41 s |
| `usage --by session`, median | 0.52 s → 0.63 s | 5.56 s → 3.70 s |
| `insights`, median | 1.78 s → 1.60 s | 19.2 s → 11.4 s |
| `thread`, median | 0.23 s → 0.41 s | 2.28 s → 1.72 s |
| Commands, highest peak memory | 21 MB → 21 MB | 95 MB → 95 MB |
<!-- end -->

Every answer matched the seed in both. 0.7.13's logs don't name their processor, so the change from it isn't comparable; these are the first runs that do, and the next release's change against them will be. 0.7.14 changed memory, which herd doesn't exercise. The first index of 10,000 sessions took 24.8 s against 10.5 s, on another processor; the next release's run on the same processor will say whether that is the machine.
