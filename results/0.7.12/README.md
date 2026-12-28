# 0.7.12

Two runs of the herd profile with Trailboss 0.7.12 on GitHub's `ubuntu-24.04` runner (4 CPUs, 16 GB, Linux 7.0), started by the release, `RUNS=5`, at herd `c681238`, with the release's static x86_64 binary, its archive checked against the release's `SHA256SUMS`, sha256 `6b3c0e77c899c0a3e3f1c4482783f24fb0a0dab953b00872705e38573595c226` (the logs predate the line that records both):

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

<!-- table herd 0.7.12 -->
| | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | `ubuntu-24.04` | `ubuntu-24.04` |
| First index, peak memory | 18.1 s, 16 MB | 184 s, 53 MB |
| Index size | 157 MB | 1.6 GB |
| 1% more sessions | 0.45 s | 4.22 s |
| Nothing new | 0.24 s | 2.17 s |
| `sessions`, median / worst, peak | 0.47 s / 0.66 s, 19 MB | 4.31 s / 4.60 s, 48 MB |
| `sessions -n 1000`, median / worst, peak | 0.50 s / 0.66 s, 23 MB | 4.57 s / 4.87 s, 52 MB |
| `sessions --filter p007`, median / worst, peak | 0.46 s / 0.56 s, 19 MB | 4.57 s / 5.32 s, 47 MB |
| `search (common word)`, median / worst, peak | 0.30 s / 0.68 s, 16 MB | 2.82 s / 3.13 s, 39 MB |
| `search (rare word)`, median / worst, peak | 0.29 s / 0.40 s, 14 MB | 2.38 s / 2.63 s, 39 MB |
| `usage`, median / worst, peak | 0.48 s / 1.03 s, 16 MB | 4.53 s / 4.61 s, 40 MB |
| `usage --by model`, median / worst, peak | 0.46 s / 0.82 s, 16 MB | 4.03 s / 4.24 s, 40 MB |
| `usage --by project`, median / worst, peak | 0.42 s / 0.43 s, 16 MB | 3.93 s / 4.64 s, 40 MB |
| `usage --by session`, median / worst, peak | 0.47 s / 0.48 s, 34 MB | 4.40 s / 5.34 s, 246 MB |
| `insights`, median / worst, peak | 1.40 s / 1.42 s, 18 MB | 11.8 s / 12.4 s, 46 MB |
| `thread`, median / worst, peak | 0.23 s / 0.24 s, 14 MB | 2.14 s / 2.30 s, 42 MB |
| `statusline`, median / worst, peak | 0.00 s / 0.25 s, 14 MB | 0.00 s / 2.59 s, 40 MB |
| Every answer matched the seed | yes | yes |
<!-- end -->

### Change from 0.7.11

<!-- change herd 0.7.11 0.7.12 -->
Not comparable: the two runs don't name the same processor (`== cpu:` in each log), so a difference may be the machine, not the release. The figures are side by side, without percentages.

| 0.7.11 → 0.7.12 | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | 24 CPUs → `ubuntu-24.04` | 24 CPUs → `ubuntu-24.04` |
| Processor | not logged | not logged |
| First index | 5.36 s → 18.1 s | 56.8 s → 184 s |
| First index, peak memory | 11 MB → 16 MB | 26 MB → 53 MB |
| 1% more sessions | 0.13 s → 0.45 s | 1.37 s → 4.22 s |
| Nothing new | 0.08 s → 0.24 s | 0.87 s → 2.17 s |
| `sessions`, median | 5.11 s → 0.47 s | 508 s → 4.31 s |
| `sessions -n 1000`, median | 5.11 s → 0.50 s | 509 s → 4.57 s |
| `sessions --filter p007`, median | 0.33 s → 0.46 s | 12.8 s → 4.57 s |
| `search (common word)`, median | 0.10 s → 0.30 s | 1.13 s → 2.82 s |
| `search (rare word)`, median | 0.08 s → 0.29 s | 0.86 s → 2.38 s |
| `usage`, median | 0.23 s → 0.48 s | 2.55 s → 4.53 s |
| `usage --by model`, median | 0.20 s → 0.46 s | 2.19 s → 4.03 s |
| `usage --by project`, median | 0.21 s → 0.42 s | 2.30 s → 3.93 s |
| `usage --by session`, median | 0.24 s → 0.47 s | 2.67 s → 4.40 s |
| `insights`, median | 1.01 s → 1.40 s | 10.9 s → 11.8 s |
| `thread`, median | 0.08 s → 0.23 s | 0.87 s → 2.14 s |
| Commands, highest peak memory | 23 MB → 34 MB | 149 MB → 246 MB |
<!-- end -->

Every answer matched the seed in both. Listing sessions now grows in step with the number of sessions, like the other commands: 0.47 s at 10,000 and 4.3 s at 100,000, where 0.7.11 took 5.1 s and 508 s on a much faster machine.

The runner has a sixth of the CPUs of the machine 0.7.11 ran on, so the other figures don't compare across the two releases; compare a release's runs with each other, or runs on the same runner.
