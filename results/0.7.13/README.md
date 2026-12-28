# 0.7.13

Two runs of the herd profile with Trailboss 0.7.13 on GitHub's `ubuntu-24.04` runner (4 CPUs, 16 GB, Linux 7.0), started by the release, `RUNS=5`, at herd `2fd2aff`, with the release's static x86_64 binary, its archive checked against the release's `SHA256SUMS`, sha256 `2129503f43e1204d588c2d8336d91a7aa7b7089d7043cdc4f8434c3bafdaa727`:

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

Every answer matched the seed in both. Peak memory is lower throughout: the first index of 100,000 sessions peaked at 28 MB, where 0.7.12 took 53 MB, and took 115 s instead of 184 s.

Some commands took longer than 0.7.12's run at 100,000 sessions (`sessions` 5.6 s against 4.3 s, `insights` 19.2 s against 11.8 s), while `search` and `thread` didn't. That's the runner, not the release: GitHub's runners of one label differ from run to run. Both releases on one desktop (24 CPUs, 64 GB, the work folder on a tmpfs, 100,000 sessions) gave the same or better for 0.7.13 on every command:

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
