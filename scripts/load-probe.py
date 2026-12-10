"""Record twenty loopback health-request timings for lesson 295."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import statistics
import time
import urllib.parse
import urllib.request

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--url', default='http://127.0.0.1:8000')
    parser.add_argument('--output', type=Path, default=Path('validation-logs/lesson295-latency.json'))
    args = parser.parse_args()
    parsed = urllib.parse.urlsplit(args.url)
    if parsed.scheme != 'http' or parsed.hostname not in ('127.0.0.1', 'localhost', '::1') or parsed.username:
        parser.error('Use an HTTP loopback URL for this local course probe.')
    def probe(_):
        started = time.perf_counter()
        with urllib.request.urlopen(args.url.rstrip('/') + '/up', timeout=5) as response:
            response.read()
            return {'status': response.status, 'latency_ms': round((time.perf_counter() - started) * 1000, 3)}
    with ThreadPoolExecutor(max_workers=4) as executor:
        samples = list(executor.map(probe, range(20)))
    timings = sorted(row['latency_ms'] for row in samples)
    record = {'passed': all(row['status'] == 200 for row in samples), 'requests': 20, 'concurrency': 4,
              'samples': samples, 'median_ms': statistics.median(timings), 'p95_ms': timings[18],
              'limit': 'Small local health workload; not a production capacity estimate'}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(record, indent=2) + '\n', encoding='utf-8')
    print(json.dumps(record), flush=True)
    return 0 if record['passed'] else 1

if __name__ == '__main__':
    raise SystemExit(main())
