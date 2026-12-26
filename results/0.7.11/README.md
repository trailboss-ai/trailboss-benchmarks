# 0.7.11

Two runs of the herd profile with Trailboss 0.7.11 on one machine (24 CPUs, 64 GB, Linux 7.3), the work folder on a tmpfs, `RUNS=5`:

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

Every answer matched the seed in both. Listing sessions grows much faster than the number of sessions (1.8 s at 10,000, 199 s at 100,000); the other commands grow about in step with it.
