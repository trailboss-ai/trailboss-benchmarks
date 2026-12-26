# Results

Each release's runs, with the settings to repeat them, are in [results/](results/). Times are medians of five; memory is the peak resident set.

## Indexing

| Release | Sessions | First index | Index size | 1% more | Nothing new |
|---|---|---|---|---|---|
| 0.7.11 | 10,000 | 3.3 s, 15 MB | 157 MB | 0.11 s | 0.06 s |
| 0.7.11 | 100,000 | 50.6 s, 32 MB | 1.6 GB | 1.6 s | 0.89 s |

## Commands

| Release | Sessions | `sessions` | `sessions --filter` | `search` | `usage` | `insights` | `thread` |
|---|---|---|---|---|---|---|---|
| 0.7.11 | 10,000 | 1.81 s | 0.23 s | 0.08 s | 0.19 s | 0.49 s | 0.07 s |
| 0.7.11 | 100,000 | 198.5 s | 5.76 s | 0.77 s | 1.70 s | 5.14 s | 0.58 s |

Every command first checks for new data, so the "nothing new" time is part of each.
