# The herd profile

A home of coding-agent sessions, as a person who has used Claude Code and Codex for a year would have, written by `herd` in the agents' own file formats. Every byte follows from a seed by integer arithmetic, so any machine writes the same home, and nothing needs downloading. This page says what the home holds; [`src/main.rs`](src/main.rs) is the definition to the byte, and its `same_seed_same_bytes` test holds it to that.

## Randomness

splitmix64, the same everywhere:

- `next`: add `0x9E3779B97F4A7C15` to the state, then mix it (`z ^= z >> 30; z *= 0xBF58476D1CE4E5B9; z ^= z >> 27; z *= 0x94D049BB133111EB; z ^= z >> 31`).
- `below(n)` is `next() % n`; `between(lo, hi)` is `lo + below(hi - lo + 1)`.
- Session `i` (from 0) has a stream of its own: the state starts at `seed ^ (i * 0x9E3779B97F4A7C15)`, then becomes `next() ^ seed`. Unmixed, nearby sessions would share draws, and hold the same runs of words.

Session `i` depends on the seed and `i` alone, so any range of sessions can be written by any number of processes: `--from F --sessions N` writes sessions `F` to `F+N-1`, and `--part K/M` only those with `i % M == K`.

## A session

Drawn from its stream in this order:

1. **Agent:** Codex if `below(4) == 0` (one session in four), Claude Code otherwise.
2. **Folder:** `/work/pNNN`, `NNN` = `below(50)` with three digits; on branch `main`.
3. **Start:** `2026-01-01T00:00:00Z` plus `below(365 * 86400 - 86400)` seconds, so it ends within 2026.
4. **Turns:** if `below(10) == 0`, `between(20, 80)` of them, otherwise `between(1, 12)`.
5. **Each turn, in order:**
   - the prompt: `between(6, 14)` words, each `WORDS[below(64)]`, joined by spaces. Session `i` with `i % 1000 == 7` adds ` quokka`, a word in no other prompt or reply, to its first prompt, for searches that find almost nothing;
   - the reply: `between(10, 40)` words, drawn the same way;
   - for Claude Code, cache write `between(0, 5000)` (Codex has none);
   - input `between(1, 5000)`, output `between(20, 2000)` and cache read `between(0, 100000)`.
6. **Id:** a UUID-shaped string, `{next() as 32 bits:08x}-{below(0x10000):04x}-4{below(0x1000):03x}-8{below(0x1000):03x}-{i:012x}`: unique, since it ends with `i`.

The 64 words are common programming words (`add`, `fix`, `test`, `login`, ...), listed in the source.

**Time:** a turn's prompt is at the session's clock, its reply `5 + output / 50` seconds later, and the next prompt 20 seconds after the reply. Timestamps are UTC ISO 8601 with milliseconds.

## Claude Code

`~/.claude/projects/<folder with / as ->/<id>.jsonl`, for example `~/.claude/projects/-work-p007/<id>.jsonl`. Per turn, two lines:

- `type: user`, `uuid: <id>-u<k>`, `sessionId`, `timestamp`, `cwd`, `gitBranch: main`, and `message: {role: user, content: <prompt>}`;
- `type: assistant`, `uuid: <id>-a<k>`, `sessionId`, `timestamp`, `cwd`, and `message: {id: msg_<id>_<k>, model: claude-sonnet-4-5, role: assistant, content: [{type: text, text: <reply>}], usage: {input_tokens, output_tokens, cache_read_input_tokens, cache_creation_input_tokens}}`.

## Codex

`~/.codex/sessions/YYYY/MM/DD/rollout-YYYY-MM-DDTHH-MM-SS-<id>.jsonl`, dated by the session's start. Every line has `timestamp`, `type` and `payload`:

- first, `session_meta`: `{id, cwd, git: {branch: main}, model_provider: openai}`;
- per turn `k`: `turn_context` (`turn_id: t<k>`, `cwd`, `model: gpt-5.1-codex`), the prompt as a `response_item` message (`role: user`, `input_text`), the reply as one (`role: assistant`, `output_text`), an `event_msg` `token_count` with `last_token_usage` (this turn) and `total_token_usage` (the session so far), each `{input_tokens, cached_input_tokens, output_tokens, total_tokens}`, and an `event_msg` `task_complete` (`turn_id`, `duration_ms`).

Codex counts cached tokens inside its input, as Codex does: its `input_tokens` is the turn's input plus its cache read, and `cached_input_tokens` the cache read.

Both models are in Trailboss's price table, so every reply has a cost.

## Totals

`herd totals --sessions N [--from F] [--seed S]` prints, on one line, what those sessions hold:

| Field | What |
|---|---|
| `sessions`, `claude`, `codex` | sessions, all and per agent |
| `responses` | replies (one per turn) |
| `input`, `output`, `cache_read`, `cache_write` | the four token counts, input without cache reads for both agents |
| `rare` | sessions whose first prompt has the rare word |

`run.sh` checks Trailboss's answers against them.
