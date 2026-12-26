# Results

Each release's runs, with the settings to repeat them, are in [results/](results/). Times are medians of five; memory is the peak resident set.

## Indexing

| Release | Sessions | First index | Index size | 1% more | Nothing new |
|---|---|---|---|---|---|
| 0.7.11 | 10,000 | 5.4 s, 11 MB | 156 MB | 0.13 s | 0.08 s |
| 0.7.11 | 100,000 | 56.8 s, 26 MB | 1.6 GB | 1.4 s | 0.87 s |

## Commands

| Release | Sessions | `sessions` | `sessions --filter` | `search` | `usage` | `insights` | `thread` |
|---|---|---|---|---|---|---|---|
| 0.7.11 | 10,000 | 5.11 s | 0.33 s | 0.10 s | 0.23 s | 1.01 s | 0.08 s |
| 0.7.11 | 100,000 | 507.7 s | 12.8 s | 1.13 s | 2.55 s | 10.9 s | 0.87 s |

Every command first checks for new data, so the "nothing new" time is part of each.
