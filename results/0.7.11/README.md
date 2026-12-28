# 0.7.11

Two runs of the herd profile with Trailboss 0.7.11 on one machine (24 CPUs, 64 GB, Linux 7.3), the work folder on a tmpfs, `RUNS=5`, at herd `c681238`, with the release's static x86_64 binary, sha256 `9a86227b59a0d6cb4973d751a4e9bba1feb2665f47b554327eeb09c7085b0b6e` (the logs predate the line that records both):

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

<!-- table herd 0.7.11 -->
| | 10,000 sessions | 100,000 sessions |
|---|---|---|
| Where | 24 CPUs | 24 CPUs |
| First index, peak memory | 5.36 s, 11 MB | 56.8 s, 26 MB |
| Index size | 156 MB | 1.6 GB |
| 1% more sessions | 0.13 s | 1.37 s |
| Nothing new | 0.08 s | 0.87 s |
| `sessions`, median / worst, peak | 5.11 s / 5.12 s, 13 MB | 508 s / 514 s, 26 MB |
| `sessions -n 1000`, median / worst, peak | 5.11 s / 5.12 s, 16 MB | 509 s / 513 s, 26 MB |
| `sessions --filter p007`, median / worst, peak | 0.33 s / 0.34 s, 13 MB | 12.8 s / 12.8 s, 26 MB |
| `search (common word)`, median / worst, peak | 0.10 s / 0.11 s, 11 MB | 1.13 s / 1.14 s, 26 MB |
| `search (rare word)`, median / worst, peak | 0.08 s / 0.08 s, 11 MB | 0.86 s / 0.87 s, 26 MB |
| `usage`, median / worst, peak | 0.23 s / 0.23 s, 11 MB | 2.55 s / 2.55 s, 26 MB |
| `usage --by model`, median / worst, peak | 0.20 s / 0.20 s, 11 MB | 2.19 s / 2.21 s, 26 MB |
| `usage --by project`, median / worst, peak | 0.21 s / 0.21 s, 11 MB | 2.30 s / 2.31 s, 26 MB |
| `usage --by session`, median / worst, peak | 0.24 s / 0.26 s, 23 MB | 2.67 s / 2.71 s, 149 MB |
| `insights`, median / worst, peak | 1.01 s / 1.01 s, 12 MB | 10.9 s / 11.0 s, 26 MB |
| `thread`, median / worst, peak | 0.08 s / 0.08 s, 10 MB | 0.87 s / 0.87 s, 26 MB |
| `statusline`, median / worst, peak | 0.00 s / 0.39 s, 10 MB | 0.00 s / 1.19 s, 25 MB |
| Every answer matched the seed | yes | yes |
<!-- end -->

Every answer matched the seed in both. Listing sessions grows much faster than the number of sessions (5.1 s at 10,000, 508 s at 100,000); the other commands grow about in step with it.

These replace the first 0.7.11 runs. Those used a generator that gave many sessions the same runs of words; since `c0c6aa1` each session's stream is mixed once from the seed and its index, so the homes differ and the earlier numbers don't compare with these.
