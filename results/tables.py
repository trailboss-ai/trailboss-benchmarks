#!/usr/bin/env python3
"""Rewrites the generated tables in the results pages from the runs' outputs.

Each release has a folder, results/<release>/, holding each run's whole output (herd-1e4.txt,
herd-1e5.txt) and a README.md written by hand around generated blocks. A block starts with one
of these lines and runs to <!-- end -->, and is replaced on each run:

  <!-- table herd 0.7.13 -->             a release's runs
  <!-- change herd 0.7.12 0.7.13 -->     the change from one release to the next
  <!-- trends -->                        results/trends.md: a table per size, a row per release
  <!-- releases -->                      RESULTS.md: a line per release

Run it from anywhere: python3 results/tables.py. It reads only the files beside it.
"""
import os, re

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SIZES = [('1e4', '10,000 sessions'), ('1e5', '100,000 sessions')]
COMMANDS = ['sessions', 'sessions -n 1000', 'sessions --filter p007', 'search (common word)',
            'search (rare word)', 'usage', 'usage --by model', 'usage --by project',
            'usage --by session', 'insights', 'thread', 'statusline']


def key(v):
    return tuple(int(x) for x in v.split('.'))


def releases():
    return sorted((d for d in os.listdir(HERE) if re.fullmatch(r'\d+\.\d+\.\d+', d)), key=key)


def parse(release, size):
    path = os.path.join(HERE, release, f'herd-{size}.txt')
    if not os.path.exists(path):
        return None
    t = open(path).read()
    m = re.search(r'^== machine: (\d+) CPUs, (\d+) GB, Linux (\S+)', t, re.M)
    cpu = re.search(r'^== cpu: (.+)$', t, re.M)
    r = {'cpus': int(m[1]), 'hosted': 'azure' in m[3], 'cpu': cpu[1].strip() if cpu else None,
         'passed': 'every check passed' in t}
    for name, label in [('first', 'first scan'), ('more', r'after \d+ more'), ('none', 'nothing new')]:
        x = re.search(rf'^{label}:\s+([\d.]+) s, peak (\d+) kB(?:, index ([\d.]+) MB)?', t, re.M)
        r[name] = (float(x[1]), int(x[2]) / 1000, float(x[3]) if x[3] else None)
    r['commands'] = {}
    for c in COMMANDS:
        x = re.search(rf'^{re.escape(c)}\s+median ([\d.]+) s, worst ([\d.]+) s, peak (\d+) kB', t, re.M)
        if x:
            r['commands'][c] = (float(x[1]), float(x[2]), int(x[3]) / 1000)
    return r


def where(r):
    place = '`ubuntu-24.04`' if r['hosted'] else f"{r['cpus']} CPUs"
    return f"{place}, {r['cpu']}" if r['cpu'] else place


def s(x):
    return f'{x:.0f} s' if x >= 100 else f'{x:.1f} s' if x >= 10 else f'{x:.2f} s'


def mb(x):
    return f'{x:,.0f} MB'


def size_mb(x):
    return f'{x / 1000:.1f} GB' if x >= 1000 else f'{x:.0f} MB'


def pct(a, b):
    return f' ({(b - a) / a * 100:+.0f}%)' if a else ''


def table(release):
    runs = [(label, parse(release, size)) for size, label in SIZES]
    runs = [(label, r) for label, r in runs if r]
    head = '| | ' + ' | '.join(label for label, _ in runs) + ' |\n|---|' + '---|' * len(runs) + '\n'
    rows = [('Where', lambda r: where(r)),
            ('First index, peak memory', lambda r: f"{s(r['first'][0])}, {mb(r['first'][1])}"),
            ('Index size', lambda r: size_mb(r['first'][2])),
            ('1% more sessions', lambda r: s(r['more'][0])),
            ('Nothing new', lambda r: s(r['none'][0]))]
    for c in COMMANDS:
        rows.append((f'`{c}`, median / worst, peak',
                     lambda r, c=c: '{} / {}, {}'.format(s(r['commands'][c][0]), s(r['commands'][c][1]), mb(r['commands'][c][2]))
                     if c in r['commands'] else ''))
    rows.append(('Every answer matched the seed', lambda r: 'yes' if r['passed'] else '**no**'))
    return head + ''.join(f'| {name} | ' + ' | '.join(f(r) for _, r in runs) + ' |\n' for name, f in rows)


def change(a, b):
    pairs = [(label, parse(a, size), parse(b, size)) for size, label in SIZES]
    pairs = [(label, x, y) for label, x, y in pairs if x and y]
    head = f'| {a} → {b} | ' + ' | '.join(label for label, _, _ in pairs) + ' |\n|---|' + '---|' * len(pairs) + '\n'

    def arrow(f, fmt):
        return lambda x, y: f'{fmt(f(x))} → {fmt(f(y))}{pct(f(x), f(y))}'
    rows = [('Where', lambda x, y: where(x) if where(x) == where(y) else f'{where(x)} → {where(y)}'),
            ('First index', arrow(lambda r: r['first'][0], s)),
            ('First index, peak memory', arrow(lambda r: r['first'][1], mb)),
            ('1% more sessions', arrow(lambda r: r['more'][0], s)),
            ('Nothing new', arrow(lambda r: r['none'][0], s))]
    for c in COMMANDS[:-1]:  # statusline answers from its cache: its median is 0
        rows.append((f'`{c}`, median', lambda x, y, c=c: arrow(lambda r: r['commands'][c][0], s)(x, y)
                     if c in x['commands'] and c in y['commands'] else ''))
    rows.append(('Commands, highest peak memory',
                 arrow(lambda r: max(v[2] for v in r['commands'].values()), mb)))
    return head + ''.join(f'| {name} | ' + ' | '.join(f(x, y) for _, x, y in pairs) + ' |\n' for name, f in rows)


def trends():
    out = []
    for size, label in SIZES:
        out.append(f'## {label}\n\n| Release | Where | First index | Index size | Nothing new | `sessions` '
                   '| `sessions --filter` | `search` | `usage` | `usage --by session` | `insights` | `thread` |\n'
                   '|---|---|---|---|---|---|---|---|---|---|---|---|\n')
        for rel in reversed(releases()):
            r = parse(rel, size)
            if not r:
                continue
            c = r['commands']
            med = lambda n: s(c[n][0]) if n in c else ''
            out.append(f"| [{rel}]({rel}/README.md) | {where(r)} | {s(r['first'][0])}, {mb(r['first'][1])} "
                       f"| {size_mb(r['first'][2])} | {s(r['none'][0])} | {med('sessions')} "
                       f"| {med('sessions --filter p007')} | {med('search (common word)')} | {med('usage')} "
                       f"| {s(c['usage --by session'][0])}, {mb(c['usage --by session'][2])} "
                       f"| {med('insights')} | {med('thread')} |\n")
        out.append('\n')
    return ''.join(out).rstrip('\n') + '\n'


def release_lines():
    lines = []
    for rel in reversed(releases()):
        runs = [parse(rel, size) for size, _ in SIZES]
        places = sorted({where(r) for r in runs if r})
        lines.append(f"- [{rel}](results/{rel}/README.md): 10,000 and 100,000 sessions, on {' and '.join(places)}.\n")
    return ''.join(lines)


def rewrite(path):
    text = open(path).read()

    def block(m):
        kind, args = m[1], m[2].split()
        if kind == 'table':
            body = table(args[1])
        elif kind == 'change':
            body = change(args[1], args[2])
        elif kind == 'trends':
            body = trends()
        else:
            body = release_lines()
        return f'{m[0].splitlines()[0]}\n{body}<!-- end -->'
    new = re.sub(r'<!-- (table|change|trends|releases)([^>]*)-->\n.*?<!-- end -->', block, text, flags=re.S)
    if new != text:
        open(path, 'w').write(new)
        print('rewrote', os.path.relpath(path, ROOT))


for rel in releases():
    rewrite(os.path.join(HERE, rel, 'README.md'))
rewrite(os.path.join(HERE, 'trends.md'))
rewrite(os.path.join(ROOT, 'RESULTS.md'))
