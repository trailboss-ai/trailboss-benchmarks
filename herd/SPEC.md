# The herd profile

A home of coding-agent sessions, as a person who has used Claude Code and Codex for a year would have, written by `herd` in the agents' own file formats. Every byte follows from a seed by integer arithmetic (splitmix64, each session's stream mixed once from the seed and its index), so any machine writes the same home, and nothing needs downloading.

## Sessions

Session `i` (from 0) is drawn from the seed and `i` alone, so any range of sessions can be written by any number of processes (`--part K/M` writes those with `i % M == K`):

- **Agent:** Codex for one session in four, Claude Code for the rest.
- **Folder:** one of 50 projects, `/work/p000` to `/work/p049`, on branch `main`.
- **Start:** a second within 2026, uniformly.
- **Turns:** 1 to 12 for nine sessions in ten, 20 to 80 for the rest.
- **A turn:** a prompt of 6 to 14 words and a reply of 10 to 40, drawn from 64 common programming words. The first prompt of every session with `i % 1000 == 7` ends with the rare word `quokka`, for searches that find almost nothing.
- **Tokens, per reply:** input 1 to 5,000, output 20 to 2,000, cache read 0 to 100,000, and for Claude Code cache write 0 to 5,000. Codex counts its cached tokens inside its input, as Codex does.
- **Models:** `claude-sonnet-4-5` and `gpt-5.1-codex`, both in Trailboss's price table.

Claude Code sessions go in `~/.claude/projects/<folder>/<id>.jsonl`, Codex sessions in `~/.codex/sessions/YYYY/MM/DD/rollout-<start>-<id>.jsonl`. Message ids are unique across the home, as the agents' are.

## Totals

`herd totals --sessions N` prints what sessions 0 to N-1 hold: sessions per agent, replies, the four token counts, and the sessions with the rare word. `run.sh` checks Trailboss's answers against them.
