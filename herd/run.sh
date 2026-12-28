#!/usr/bin/env bash
# Runs the herd benchmark (SPEC.md) with a released trailboss binary: a synthetic home of
# sessions written from the seed, indexed from nothing, then grown and indexed again, then
# the everyday commands asked RUNS times each, and every answer checked against the totals
# regenerated from the seed. Everything is measured from outside, as a user could: wall time
# and peak resident memory (/usr/bin/time), and the size of the folders on disk (du).
#
#   TRAILBOSS_BIN=/path/to/trailboss herd/run.sh
#
# Settings, from the environment:
#   TRAILBOSS_BIN  the binary (default: trailboss on PATH)
#   WORK           where the home goes (default: /dev/shm/herd; it is deleted first). On this
#                  machine it must be on a tmpfs, so a run's gigabytes of writes spare the disk;
#                  only a GitHub runner, thrown away after, may use its disk
#   SESSIONS       sessions in the home before the first index (default 10000)
#   ADD            sessions added after it, before the second (default SESSIONS / 100)
#   PARTS          generators run in parallel (default: the CPU count)
#   SEED           the seed (default 1)
#   RUNS           times each command is asked (default 5)
#
# The run uses a home of its own (HOME=WORK/home, XDG_* unset): it never reads or writes your
# agents' folders or your own index. What it prints goes to WORK/run.log too.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
tb=${TRAILBOSS_BIN:-trailboss}
work=${WORK:-/dev/shm/herd}
mkdir -p "$work"
if [ "${GITHUB_ACTIONS:-}" != true ] && [ "$(stat -f -c %T "$work")" != tmpfs ]; then
  echo "run: $work is not on a tmpfs; set WORK to a folder under /dev/shm or another tmpfs" >&2
  exit 1
fi
sessions=${SESSIONS:-10000} add=${ADD:-$((${SESSIONS:-10000} / 100))}
parts=${PARTS:-$(nproc)} seed=${SEED:-1} runs=${RUNS:-5}
tb=$(command -v "$tb") || { echo "run: no trailboss binary (set TRAILBOSS_BIN)" >&2; exit 1; }

if command -v cargo > /dev/null; then cargo build --release --quiet --manifest-path "$here/Cargo.toml"; fi
herd=$here/target/release/herd
rm -rf "$work" && mkdir -p "$work/home" && cd "$work"
exec > >(tee run.log) 2>&1
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_STATE_HOME XDG_CACHE_HOME XDG_RUNTIME_DIR
export HOME=$work/home
data=$HOME/.local/share/trailboss

# timed CMD...: runs it with its output dropped; sets secs and kb (peak resident memory).
timed() {
  /usr/bin/time -f '%e %M' -o "$work/time.txt" "$@" > /dev/null
  read -r secs kb < "$work/time.txt"
}
write() {  # write FROM N: sessions FROM..FROM+N, PARTS generators at once
  local k pids=()
  for ((k = 0; k < parts; k++)); do
    "$herd" write "$HOME" --sessions "$2" --from "$1" --part "$k/$parts" --seed "$seed" &
    pids+=($!)
  done
  # By their ids: a bare wait in bash 5.2 also waits for the tee above, which never ends.
  wait "${pids[@]}"
}
size() { du -sb "$1" | cut -f1; }
mb() { awk -v b="$1" 'BEGIN { printf "%.1f MB", b / 1e6 }'; }

echo "== trailboss $("$tb" version | head -1), herd: SESSIONS=$sessions ADD=$add SEED=$seed RUNS=$runs"
echo "== machine: $(nproc) CPUs, $(awk '/MemTotal/ {printf "%.0f GB", $2 / 1e6}' /proc/meminfo), $(uname -sr)"
# The processor too: runners of one label land on different ones, and query times follow.
echo "== cpu: $(awk -F': ' '/^model name/ {print $2; exit}' /proc/cpuinfo)"
echo "== source: $(git -C "$here" describe --always --dirty --abbrev=12 2> /dev/null || echo unknown), binary sha256 $(sha256sum "$tb" | cut -d" " -f1)"

start=$(date +%s.%N)
write 0 "$sessions"
echo "home: $sessions sessions, $(mb "$(size "$HOME/.claude")") Claude Code + $(mb "$(size "$HOME/.codex")") Codex, written in $(awk -v a="$start" -v b="$(date +%s.%N)" 'BEGIN {printf "%.2f", b - a}') s"

echo
echo "== index"
timed "$tb" scan
echo "first scan:        ${secs} s, peak ${kb} kB, index $(mb "$(size "$data")")"
write "$sessions" "$add"
timed "$tb" scan
echo "after $add more:   ${secs} s, peak ${kb} kB, index $(mb "$(size "$data")")"
timed "$tb" scan
echo "nothing new:       ${secs} s, peak ${kb} kB"

echo
echo "== commands (each $runs times; median and worst wall time, worst peak memory)"
id=$("$tb" --json sessions -n 1 | python3 -c 'import json,sys; r=json.load(sys.stdin)[0]; print(r["agent"] + ":" + r["id"])')
ask() {  # ask LABEL CMD...
  local label=$1 all=() peak=0 r; shift
  for ((r = 0; r < runs; r++)); do
    timed "$tb" "$@"
    all+=("$secs"); [ "$kb" -gt "$peak" ] && peak=$kb
  done
  printf '%-28s %s\n' "$label" "$(printf '%s\n' "${all[@]}" | sort -n | awk -v p="$peak" \
    '{a[NR]=$1} END {printf "median %.3f s, worst %.3f s, peak %d kB", a[int((NR+1)/2)], a[NR], p}')"
}
ask "sessions"                  sessions
ask "sessions -n 1000"          sessions -n 1000
ask "sessions --filter p007"    sessions --filter p007
ask "search (common word)"      search login
ask "search (rare word)"        search quokka
ask "usage"                     usage
ask "usage --by model"          usage --by model
ask "usage --by project"        usage --by project
ask "usage --by session"        usage --by session
ask "insights"                  insights
ask "thread"                    thread "$id"
ask "statusline"                statusline

echo
echo "== checks against the seed"
want=$("$herd" totals --sessions $((sessions + add)) --seed "$seed")
echo "expected: $want"
"$tb" --json usage --by all > usage.json
"$tb" --json search quokka -n 100000 > rare.json
"$tb" --json sessions -n 1000000 > sessions.json
WANT=$want python3 - <<'EOF'
import json, os, sys
want = dict(kv.split("=") for kv in os.environ["WANT"].split())
want = {k: int(v) for k, v in want.items()}
u = json.load(open("usage.json"))[0]
s = json.load(open("sessions.json"))
got = {
    "sessions": len(s),
    "claude": sum(r["agent"] == "claude" for r in s),
    "codex": sum(r["agent"] == "codex" for r in s),
    "responses": u["responses"], "input": u["input"], "output": u["output"],
    "cache_read": u["cache_read"], "cache_write": u["cache_write"],
    "rare": len({r["session_id"] for r in json.load(open("rare.json"))}),
}
bad = [f"{k}: {got[k]}, expected {want[k]}" for k in want if got[k] != want[k]]
print("\n".join(bad) if bad else "every check passed")
sys.exit(1 if bad else 0)
EOF
