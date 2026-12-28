# Results

Each release's runs, with the settings to repeat them, are in [results/](results/). Times are medians of five; memory is the peak resident set.

## Indexing

| Release | Where | Sessions | First index | Index size | 1% more | Nothing new |
|---|---|---|---|---|---|---|
| 0.7.11 | 24 CPUs | 10,000 | 5.4 s, 11 MB | 156 MB | 0.13 s | 0.08 s |
| 0.7.11 | 24 CPUs | 100,000 | 56.8 s, 26 MB | 1.6 GB | 1.4 s | 0.87 s |
| 0.7.12 | `ubuntu-24.04` | 10,000 | 18.1 s, 16 MB | 157 MB | 0.45 s | 0.24 s |
| 0.7.12 | `ubuntu-24.04` | 100,000 | 184.2 s, 53 MB | 1.6 GB | 4.22 s | 2.17 s |
| 0.7.13 | `ubuntu-24.04` | 10,000 | 10.5 s, 12 MB | 157 MB | 0.33 s | 0.24 s |
| 0.7.13 | `ubuntu-24.04` | 100,000 | 115.1 s, 28 MB | 1.6 GB | 3.45 s | 2.30 s |

## Commands

| Release | Where | Sessions | `sessions` | `sessions --filter` | `search` | `usage` | `insights` | `thread` |
|---|---|---|---|---|---|---|---|---|
| 0.7.11 | 24 CPUs | 10,000 | 5.11 s | 0.33 s | 0.10 s | 0.23 s | 1.01 s | 0.08 s |
| 0.7.11 | 24 CPUs | 100,000 | 507.7 s | 12.8 s | 1.13 s | 2.55 s | 10.9 s | 0.87 s |
| 0.7.12 | `ubuntu-24.04` | 10,000 | 0.47 s | 0.46 s | 0.30 s | 0.48 s | 1.40 s | 0.23 s |
| 0.7.12 | `ubuntu-24.04` | 100,000 | 4.31 s | 4.57 s | 2.82 s | 4.53 s | 11.8 s | 2.14 s |
| 0.7.13 | `ubuntu-24.04` | 10,000 | 0.52 s | 0.51 s | 0.27 s | 0.55 s | 1.78 s | 0.23 s |
| 0.7.13 | `ubuntu-24.04` | 100,000 | 5.57 s | 5.46 s | 2.74 s | 5.80 s | 19.2 s | 2.28 s |

"24 CPUs" is one desktop (24 CPUs, 64 GB, Linux 7.3, the work folder on a tmpfs); `ubuntu-24.04` is GitHub's runner (4 CPUs, 16 GB). Compare rows of the same place; even then, two runs on `ubuntu-24.04` can land on different hardware ([0.7.13](results/0.7.13/README.md) compares 0.7.12 and 0.7.13 on one machine).

Every command first checks for new data, so the "nothing new" time is part of each.
