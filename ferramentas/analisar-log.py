import re, sys, os, glob, json, statistics, datetime as dt
ANSI = re.compile(r'\x1b\[[0-9;]*m')
HOST = re.compile(r'^(\S+Z)\s+INFO\s+larp_gpu::host:\s+([\d.]+) fps, ([\d.]+) ms/frame .*?, (\d+) draws/frame')
RITMO = re.compile(r'^(\S+Z).*9\.3 ritmo estavel: .*?quadro mediano ([\d.]+) ms, p95 ([\d.]+), p99 ([\d.]+), desvio ([\d.]+) ms, quedas brutas .*?(\d+) (?:alvo|\s)')
BUCKETS = [(300, 1500), (1500, 3000), (3000, 4500), (4500, 6000), (6000, 8000), (8000, 10**9)]
def ts(s): return dt.datetime.fromisoformat(s.replace('Z', '+00:00'))
def analyze(path):
    samples = []; first = last = None; ritmo = []
    with open(path, encoding='utf-8', errors='replace') as f:
        for raw in f:
            line = ANSI.sub('', raw).strip()
            m = HOST.match(line)
            if m:
                t = ts(m.group(1)); first = first or t; last = t
                fps, ms, draws = float(m.group(2)), float(m.group(3)), int(m.group(4))
                if draws >= 300 and fps > 0: samples.append((fps, draws))
                continue
            m = re.match(r'^(\S+Z)', line)
            if m and first is None:
                try: first = ts(m.group(1))
                except Exception: pass
    if not samples: return None
    out = {'arquivo': os.path.basename(path), 'inicio_utc': first.isoformat() if first else '', 'fim_utc': last.isoformat() if last else '',
           'amostras': len(samples), 'min_jogados': round(len(samples) * 5 / 60, 1),
           'fps_medio': round(statistics.mean(s[0] for s in samples), 1),
           'draws_medio': round(statistics.mean(s[1] for s in samples))}
    for lo, hi in BUCKETS:
        b = [s[0] for s in samples if lo <= s[1] < hi]
        key = f'{lo}-{hi if hi < 10**9 else "mais"}'
        out[key] = (round(statistics.mean(b), 1), len(b)) if b else None
    return out
if __name__ == '__main__':
    res = [r for p in sys.argv[1:] if (r := analyze(p))]
    print(json.dumps(res, indent=1, ensure_ascii=False))
