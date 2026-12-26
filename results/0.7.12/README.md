# 0.7.12

Two runs of the herd profile with Trailboss 0.7.12 on GitHub's `ubuntu-24.04` runner (4 CPUs, 16 GB, Linux 7.0), started by the release, `RUNS=5`, at herd `c681238`, with the release's static x86_64 binary, its archive checked against the release's `SHA256SUMS`, sha256 `6b3c0e77c899c0a3e3f1c4482783f24fb0a0dab953b00872705e38573595c226` (the logs predate the line that records both):

- [herd-1e4.txt](herd-1e4.txt): `SESSIONS=10000`
- [herd-1e5.txt](herd-1e5.txt): `SESSIONS=100000`

Every answer matched the seed in both. Listing sessions now grows in step with the number of sessions, like the other commands: 0.47 s at 10,000 and 4.3 s at 100,000, where 0.7.11 took 5.1 s and 508 s on a much faster machine.

The runner has a sixth of the CPUs of the machine 0.7.11 ran on, so the other figures don't compare across the two releases; compare a release's runs with each other, or runs on the same runner.
