# 0.7.11

Two runs of the herd profile with Trailboss 0.7.11 on one machine (24 CPUs, 64 GB, Linux 7.3), the work folder on a tmpfs, `RUNS=5`, at herd `c681238`, with the release's static x86_64 binary, sha256 `9a86227b59a0d6cb4973d751a4e9bba1feb2665f47b554327eeb09c7085b0b6e` (the logs predate the line that records both):

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

Every answer matched the seed in both. Listing sessions grows much faster than the number of sessions (5.1 s at 10,000, 508 s at 100,000); the other commands grow about in step with it.

These replace the first 0.7.11 runs. Those used a generator that gave many sessions the same runs of words; since `c0c6aa1` each session's stream is mixed once from the seed and its index, so the homes differ and the earlier numbers don't compare with these.
