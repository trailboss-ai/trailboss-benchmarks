# Results

Each release's runs, with the settings to repeat them, are in [results/](results/): a page per release with its runs' table, each run's whole output, and its change from the release before when both ran on the same kind of machine. [results/trends.md](results/trends.md) has each size release by release. Times are medians of five; memory is the peak resident set. The tables are generated from the outputs by `results/tables.py`.

## Releases

<!-- releases -->
- [0.7.14](results/0.7.14/README.md): 10,000 and 100,000 sessions, on `ubuntu-24.04`, AMD EPYC 9V45 96-Core Processor and `ubuntu-24.04`, AMD EPYC 9V74 80-Core Processor.
- [0.7.13](results/0.7.13/README.md): 10,000 and 100,000 sessions, on `ubuntu-24.04`.
- [0.7.12](results/0.7.12/README.md): 10,000 and 100,000 sessions, on `ubuntu-24.04`.
- [0.7.11](results/0.7.11/README.md): 10,000 and 100,000 sessions, on 24 CPUs.
<!-- end -->

## Machines

"24 CPUs" is one desktop (24 CPUs, 64 GB, Linux 7.3, the work folder on a tmpfs); `ubuntu-24.04` is GitHub's runner (4 CPUs, 16 GB). Compare runs of the same place; even then, two runs on `ubuntu-24.04` can land on different hardware ([0.7.13](results/0.7.13/README.md) compares 0.7.12 and 0.7.13 on one machine). Logs written since `run.sh` began recording it name their processor (`== cpu:`).

Every command first checks for new data, so the "nothing new" time is part of each.
