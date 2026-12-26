//! A synthetic home of coding-agent sessions (SPEC.md): Claude Code and Codex transcripts, in
//! their own file formats, every byte following from a seed by integer arithmetic.
//!
//!   herd write <home> --sessions N [--from F] [--part K/M] [--seed S]
//!   herd totals --sessions N [--from F] [--seed S]
//!
//! `write` writes sessions F..F+N (only those with index % M == K, so M processes can share
//! the work) under <home>/.claude and <home>/.codex. `totals` prints what they hold, for
//! checking a tool's answers against.

use std::fmt::Write as _;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::exit;

/// 2026-01-01T00:00:00Z: sessions are spread over the year after it.
const START: u64 = 1_767_225_600;
const YEAR: u64 = 365 * 86_400;
const PROJECTS: u64 = 50;
/// One session in this many has the rare word in its first prompt.
const RARE_EVERY: u64 = 1000;
const RARE: &str = "quokka";
const WORDS: [&str; 64] = [
    "add", "fix", "test", "login", "cache", "parser", "route", "schema", "index", "query", "retry",
    "timeout", "config", "build", "flaky", "error", "handler", "client", "server", "token",
    "session", "migrate", "rename", "split", "merge", "review", "bench", "memory", "thread",
    "lock", "queue", "worker", "deploy", "docs", "readme", "lint", "format", "crate", "module",
    "struct", "field", "enum", "trait", "async", "stream", "buffer", "file", "path", "folder",
    "upload", "download", "page", "button", "form", "table", "chart", "export", "import", "date",
    "time", "zone", "price", "order", "invoice",
];

/// splitmix64: small, fast, and the same everywhere.
struct Rng(u64);
impl Rng {
    /// Item i's stream, mixed once: unmixed, the streams of nearby items share draws, and
    /// different sessions hold the same runs of words.
    fn new(seed: u64, i: u64) -> Self {
        let mut r = Rng(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        r.0 = r.next() ^ seed;
        r
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn between(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.below(hi - lo + 1)
    }
}

#[derive(Default)]
struct Totals {
    claude: u64,
    codex: u64,
    responses: u64,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
    rare: u64,
}

struct Turn {
    prompt: String,
    reply: String,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
}

struct Session {
    i: u64,
    codex: bool,
    id: String,
    cwd: String,
    start: u64,
    turns: Vec<Turn>,
}

fn session(seed: u64, i: u64) -> Session {
    let mut r = Rng::new(seed, i);
    let codex = r.below(4) == 0;
    let cwd = format!("/work/p{:03}", r.below(PROJECTS));
    let start = START + r.below(YEAR - 86_400);
    // Mostly short sessions, a few long ones.
    let n = if r.below(10) == 0 {
        r.between(20, 80)
    } else {
        r.between(1, 12)
    };
    let turns = (0..n)
        .map(|t| {
            let mut prompt = words(&mut r, 6, 14);
            if t == 0 && i % RARE_EVERY == 7 {
                prompt.push(' ');
                prompt.push_str(RARE);
            }
            let reply = words(&mut r, 10, 40);
            let cache_write = if codex { 0 } else { r.between(0, 5_000) };
            Turn {
                prompt,
                reply,
                input: r.between(1, 5_000),
                output: r.between(20, 2_000),
                cache_read: r.between(0, 100_000),
                cache_write,
            }
        })
        .collect();
    let id = format!(
        "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
        r.next() as u32,
        r.below(0x1_0000),
        r.below(0x1000),
        r.below(0x1000),
        i
    );
    Session {
        i,
        codex,
        id,
        cwd,
        start,
        turns,
    }
}

fn words(r: &mut Rng, lo: u64, hi: u64) -> String {
    let n = r.between(lo, hi);
    let mut s = String::new();
    for k in 0..n {
        if k > 0 {
            s.push(' ');
        }
        s.push_str(WORDS[r.below(WORDS.len() as u64) as usize]);
    }
    s
}

/// ISO 8601 in UTC with milliseconds, from seconds since the epoch (Howard Hinnant's days-to-civil).
fn iso(secs: u64, ms: u64) -> String {
    let (y, m, d) = civil(secs / 86_400);
    let s = secs % 86_400;
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{ms:03}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

fn civil(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + u64::from(m <= 2), m, d)
}

fn claude(s: &Session) -> String {
    let id = &s.id;
    let cwd = &s.cwd;
    let mut out = String::new();
    let mut t = s.start;
    for (k, turn) in s.turns.iter().enumerate() {
        let ts = iso(t, 0);
        let _ = writeln!(
            out,
            r#"{{"type":"user","uuid":"{id}-u{k}","sessionId":"{id}","timestamp":"{ts}","cwd":"{cwd}","gitBranch":"main","message":{{"role":"user","content":"{}"}}}}"#,
            turn.prompt
        );
        t += 5 + (turn.output / 50);
        let ts = iso(t, 0);
        let usage = format!(
            r#"{{"input_tokens":{},"output_tokens":{},"cache_read_input_tokens":{},"cache_creation_input_tokens":{}}}"#,
            turn.input, turn.output, turn.cache_read, turn.cache_write
        );
        let _ = writeln!(
            out,
            r#"{{"type":"assistant","uuid":"{id}-a{k}","sessionId":"{id}","timestamp":"{ts}","cwd":"{cwd}","message":{{"id":"msg_{}_{k}","model":"claude-sonnet-4-5","role":"assistant","content":[{{"type":"text","text":"{}"}}],"usage":{usage}}}}}"#,
            s.i, turn.reply
        );
        t += 20;
    }
    out
}

fn codex(s: &Session) -> String {
    let (id, cwd) = (&s.id, &s.cwd);
    let mut out = String::new();
    let mut t = s.start;
    let _ = writeln!(
        out,
        r#"{{"timestamp":"{}","type":"session_meta","payload":{{"id":"{id}","cwd":"{cwd}","git":{{"branch":"main"}},"model_provider":"openai"}}}}"#,
        iso(t, 0)
    );
    let (mut ti, mut tc, mut to) = (0, 0, 0);
    for (k, turn) in s.turns.iter().enumerate() {
        let _ = writeln!(
            out,
            r#"{{"timestamp":"{}","type":"turn_context","payload":{{"turn_id":"t{k}","cwd":"{cwd}","model":"gpt-5.1-codex"}}}}"#,
            iso(t, 100)
        );
        let _ = writeln!(
            out,
            r#"{{"timestamp":"{}","type":"response_item","payload":{{"type":"message","role":"user","content":[{{"type":"input_text","text":"{}"}}]}}}}"#,
            iso(t, 200),
            turn.prompt
        );
        t += 5 + (turn.output / 50);
        let _ = writeln!(
            out,
            r#"{{"timestamp":"{}","type":"response_item","payload":{{"type":"message","role":"assistant","content":[{{"type":"output_text","text":"{}"}}]}}}}"#,
            iso(t, 0),
            turn.reply
        );
        // Codex counts cached tokens inside input_tokens.
        let input = turn.input + turn.cache_read;
        ti += input;
        tc += turn.cache_read;
        to += turn.output;
        let _ = writeln!(
            out,
            r#"{{"timestamp":"{}","type":"event_msg","payload":{{"type":"token_count","info":{{"total_token_usage":{{"input_tokens":{ti},"cached_input_tokens":{tc},"output_tokens":{to},"total_tokens":{}}},"last_token_usage":{{"input_tokens":{input},"cached_input_tokens":{},"output_tokens":{},"total_tokens":{}}}}}}}}}"#,
            iso(t, 100),
            ti + to,
            turn.cache_read,
            turn.output,
            input + turn.output
        );
        let _ = writeln!(
            out,
            r#"{{"timestamp":"{}","type":"event_msg","payload":{{"type":"task_complete","turn_id":"t{k}","duration_ms":{}}}}}"#,
            iso(t, 200),
            (5 + turn.output / 50) * 1000
        );
        t += 20;
    }
    out
}

fn path(home: &Path, s: &Session) -> PathBuf {
    if s.codex {
        let (y, m, d) = civil(s.start / 86_400);
        let stamp = iso(s.start, 0);
        let hms = stamp[11..19].replace(':', "-");
        home.join(format!(
            ".codex/sessions/{y:04}/{m:02}/{d:02}/rollout-{y:04}-{m:02}-{d:02}T{hms}-{}.jsonl",
            s.id
        ))
    } else {
        home.join(format!(
            ".claude/projects/{}/{}.jsonl",
            s.cwd.replace('/', "-"),
            s.id
        ))
    }
}

struct Args {
    home: Option<PathBuf>,
    sessions: u64,
    from: u64,
    part: (u64, u64),
    seed: u64,
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = Args {
        home: None,
        sessions: 1000,
        from: 0,
        part: (0, 1),
        seed: 1,
    };
    let num = |v: Option<String>, f: &str| -> Result<u64, String> {
        v.and_then(|v| v.parse().ok())
            .ok_or(format!("{f} needs a number"))
    };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--sessions" => a.sessions = num(it.next(), "--sessions")?,
            "--from" => a.from = num(it.next(), "--from")?,
            "--seed" => a.seed = num(it.next(), "--seed")?,
            "--part" => {
                let v = it.next().unwrap_or_default();
                let (k, m) = v.split_once('/').ok_or("--part needs K/M")?;
                a.part = (
                    k.parse().map_err(|_| "bad K")?,
                    m.parse().map_err(|_| "bad M")?,
                );
                if a.part.1 == 0 || a.part.0 >= a.part.1 {
                    return Err("--part K/M needs K < M".into());
                }
            }
            _ if a.home.is_none() && !x.starts_with('-') => a.home = Some(x.into()),
            _ => return Err(format!("unknown argument {x}")),
        }
    }
    Ok(a)
}

fn write(a: &Args) -> io::Result<()> {
    let home = a
        .home
        .as_deref()
        .ok_or_else(|| io::Error::other("write needs a home folder"))?;
    let (k, m) = a.part;
    for i in (a.from..a.from + a.sessions).filter(|i| i % m == k) {
        let s = session(a.seed, i);
        let p = path(home, &s);
        if let Some(dir) = p.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut f = BufWriter::new(fs::File::create(&p)?);
        f.write_all(if s.codex { codex(&s) } else { claude(&s) }.as_bytes())?;
        f.flush()?;
    }
    Ok(())
}

fn totals(a: &Args) -> Totals {
    let mut t = Totals::default();
    for i in a.from..a.from + a.sessions {
        let s = session(a.seed, i);
        if s.codex {
            t.codex += 1
        } else {
            t.claude += 1
        }
        if i % RARE_EVERY == 7 {
            t.rare += 1;
        }
        for turn in &s.turns {
            t.responses += 1;
            t.input += turn.input;
            t.output += turn.output;
            t.cache_read += turn.cache_read;
            t.cache_write += turn.cache_write;
        }
    }
    t
}

fn main() {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    let a = parse(args).unwrap_or_else(|e| {
        eprintln!("herd: {e}");
        exit(2)
    });
    match cmd.as_str() {
        "write" => {
            if let Err(e) = write(&a) {
                eprintln!("herd: {e}");
                exit(1);
            }
        }
        "totals" => {
            let t = totals(&a);
            println!(
                "sessions={} claude={} codex={} responses={} input={} output={} cache_read={} cache_write={} rare={}",
                t.claude + t.codex,
                t.claude,
                t.codex,
                t.responses,
                t.input,
                t.output,
                t.cache_read,
                t.cache_write,
                t.rare
            );
        }
        _ => {
            eprintln!(
                "usage: herd write <home> --sessions N [--from F] [--part K/M] [--seed S]\n       herd totals --sessions N [--from F] [--seed S]"
            );
            exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_sessions_share_a_run_of_words() {
        // Unmixed, a session's stream is a nearby session's shifted by a few draws, and long
        // runs of its words turn up in the other.
        let mut seen = std::collections::HashMap::new();
        for i in 0..2000 {
            for t in session(1, i).turns {
                for text in [t.prompt, t.reply] {
                    let w: Vec<&str> = text.split(' ').collect();
                    for run in w.windows(10) {
                        let first = *seen.entry(run.join(" ")).or_insert(i);
                        assert_eq!(first, i, "sessions {first} and {i} share {run:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn same_seed_same_bytes() {
        let a = session(1, 42);
        let b = session(1, 42);
        assert_eq!(claude(&a), claude(&b));
        assert_ne!(claude(&session(2, 42)), claude(&a));
    }

    #[test]
    fn dates() {
        assert_eq!(iso(START, 0), "2026-01-01T00:00:00.000Z");
        assert_eq!(
            iso(START + 59 * 86_400 + 3661, 5),
            "2026-03-01T01:01:01.005Z"
        );
    }
}
