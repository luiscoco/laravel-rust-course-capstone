"""Verify local production lessons and rehearse rollback without external credentials."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import hashlib
import hmac
import http.client
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request

from production_support import Client, Docker, free_port, production_env, wait_for

try:
    import websocket
except ImportError:
    raise SystemExit('Install the verifier dependency: python -m pip install -r scripts/requirements-production.txt')

ROOT = Path(__file__).resolve().parent.parent

def snapshot_repository(destination):
    excluded = {'.git', 'target', 'node_modules', 'storage', 'validation-logs', '.reference', '.vite', '__pycache__'}
    for folder, directories, filenames in os.walk(ROOT):
        directories[:] = [name for name in directories if name not in excluded]
        for filename in filenames:
            source = Path(folder) / filename
            if filename.startswith('.env') and not filename.endswith('.example'):
                continue
            if source.suffix in ('.log', '.sqlite', '.db', '.exe', '.dll', '.pdb'):
                continue
            target = destination / source.relative_to(ROOT)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
    def git(*args):
        return subprocess.run(['git', '-c', 'core.autocrlf=false', '-c', 'commit.gpgsign=false',
                               '-c', 'user.name=Course validation', '-c', 'user.email=course-validation@localhost',
                               '-c', 'core.hooksPath=' + str(destination / '.no-hooks'), '-C', str(destination), *args],
                              check=True, capture_output=True, text=True).stdout.strip()
    git('init', '--initial-branch=main')
    git('add', '.')
    git('commit', '-m', 'Known-good production lesson baseline')
    git('tag', 'known-good')
    return git, git('rev-parse', 'HEAD')

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--image', default='course-ai-capstone:production-local')
    parser.add_argument('--skip-build', action='store_true', help='Use an already-built matching production-services image')
    parser.add_argument('--skip-rollback', action='store_true', help='Debug runtime checks without repeating rollback builds')
    parser.add_argument('--output', type=Path, default=ROOT / 'validation-logs/local-production.json')
    args = parser.parse_args()
    if not shutil.which('docker') or not shutil.which('git'):
        parser.error('Install Docker and Git before running this local verifier.')
    logs = args.output.resolve().parent
    logs.mkdir(parents=True, exist_ok=True)
    record = {'passed': False, 'date': '2026-12-09', 'image': args.image, 'checks': [], 'external_provider_calls': 0}
    def passed(name, lessons, **evidence):
        record['checks'].append({'name': name, 'lessons': lessons, 'passed': True, **evidence})
        args.output.write_text(json.dumps(record, indent=2) + '\n', encoding='utf-8')
        print(name + ': passed', flush=True)
    with tempfile.TemporaryDirectory(prefix='course-production-') as directory, Docker(logs, directory) as docker:
        if not args.skip_build:
            docker.build(ROOT, args.image, 'production')
        record['image_id'] = json.loads(docker.command('image', 'inspect', args.image).stdout)[0]['Id']
        passed('locked service-enabled release build', [282, 287, 290], features=['production-services'])
        database = docker.start('db', 'postgres:17-alpine',
                                {'POSTGRES_USER': 'course', 'POSTGRES_PASSWORD': secrets.token_hex(16), 'POSTGRES_DB': 'course'})
        # Private generated credentials stay in disposable env files.
        metadata = json.loads(docker.command('inspect', database).stdout)[0]
        password = next(value.split('=', 1)[1] for value in metadata['Config']['Env'] if value.startswith('POSTGRES_PASSWORD='))
        redis = docker.start('redis', 'redis:7.4-alpine')
        wait_for(lambda: docker.command('exec', database, 'pg_isready', '-U', 'course', '-d', 'course', check=False).returncode == 0,
                 'PostgreSQL did not become ready')
        wait_for(lambda: docker.command('exec', redis, 'redis-cli', 'ping', check=False).stdout.strip() == 'PONG',
                 'Redis did not become ready')
        token = secrets.token_urlsafe(32)
        env = production_env('http://127.0.0.1:8000', f'postgres://course:{password}@{database}:5432/course',
                             f'redis://{redis}:6379/0', token)
        def sql(statement):
            return docker.command('exec', database, 'psql', '-XAt', '-v', 'ON_ERROR_STOP=1', '-U', 'course', '-d', 'course',
                                  '-c', statement).stdout.strip()
        setup = docker.run(args.image, env, './app', 'migrate', '--force')
        migrations_before_repeat = sql('SELECT count(*) FROM migrations')
        repeat = docker.run(args.image, env, './app', 'migrate', '--force')
        (logs / 'production-migrations.log').write_text(setup.stdout + repeat.stdout + setup.stderr + repeat.stderr, encoding='utf-8')
        assert int(migrations_before_repeat) > 0 and sql('SELECT count(*) FROM migrations') == migrations_before_repeat
        passed('production migrations and repeat no-op', [285])
        def role_env(role):
            return {**env, 'DATABASE_URL': env['DATABASE_URL'] + '?application_name=' + role}
        def start_web(role, image=None, overrides=None):
            number = free_port()
            current = {**role_env(role), 'APP_URL': f'http://127.0.0.1:{number}', **(overrides or {})}
            aliases = ['--network-alias', 'capstone'] if role == 'limits' else []
            name = docker.start(role, image or args.image, current, extra=[*aliases, '--publish', f'127.0.0.1:{number}:8000'])
            client = Client(current['APP_URL'], token)
            def healthy():
                try:
                    return client.request('/up') is not None
                except (OSError, AssertionError):
                    return False
            wait_for(healthy, role + ' did not become ready')
            return name, client
        @contextmanager
        def table_lock():
            label = docker.prefix + '-holder'
            process = subprocess.Popen(['docker', 'exec', '--env', 'PGAPPNAME=' + label, database, 'psql',
                                        '-XAt', '-v', 'ON_ERROR_STOP=1', '-U', 'course', '-d', 'course', '-c',
                                        'BEGIN; LOCK TABLE course_documents IN ACCESS EXCLUSIVE MODE; SELECT pg_sleep(60); COMMIT;'],
                                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                wait_for(lambda: sql(f"SELECT count(*) FROM pg_stat_activity WHERE application_name='{label}' AND wait_event='PgSleep'") == '1',
                         'The test transaction did not acquire its table lock')
                yield
            finally:
                sql(f"SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE application_name='{label}'")
                process.wait(timeout=10)
        def rag(client):
            return client.request('/api/rag-answers', {'text': 'Explain routing', 'framework_version': 'not-indexed'})
        a, first = start_web('web-a')
        b, second = start_web('web-b')
        first.request('/')
        assert list(first.cookies), 'The web profile did not create its session cookies'
        session_before = set(docker.command('exec', redis, 'redis-cli', '--raw', '--scan').stdout.splitlines())
        assert session_before, 'The first replica did not persist its session in Redis'
        first.base = second.base
        first.request('/')
        session_after = set(docker.command('exec', redis, 'redis-cli', '--raw', '--scan').stdout.splitlines())
        assert session_before == session_after, 'The second replica did not reuse the persisted Redis session'
        first.base = next(value.split('=', 1)[1] for value in json.loads(docker.command('inspect', a).stdout)[0]['Config']['Env']
                          if value.startswith('APP_URL='))
        assert rag(first)['grounded'] is False
        assert rag(second)['grounded'] is False
        before_result = docker.command('exec', b, './app', 'course:checkpoint-status', 'shared')
        before = before_result.stdout + before_result.stderr
        assert '"value":null' in before
        invalid = docker.command('exec', a, './app', 'course:checkpoint', 'bad id', 'invalid', check=False)
        assert invalid.returncode != 0
        docker.command('exec', a, './app', 'course:checkpoint', 'shared', 'across-replicas')
        pending = docker.command('exec', b, './app', 'course:checkpoint-status', 'shared')
        assert '"value":null' in pending.stdout + pending.stderr
        worker = docker.start('worker', args.image, role_env('worker'),
                              args=['./app', 'queue:work', '--stop-when-empty', '--max-time=30', '--sleep=1'])
        assert docker.command('wait', worker, timeout=60).stdout.strip() == '0'
        assert 'Production checkpoint saved' in docker.logs_text(worker)
        completed = docker.command('exec', b, './app', 'course:checkpoint-status', 'shared')
        assert 'across-replicas' in completed.stdout + completed.stderr
        passed('shared Redis sessions, queue and cache across replicas', [287, 288])
        with ThreadPoolExecutor(max_workers=6) as executor:
            with table_lock():
                futures = [executor.submit(rag, Client(client.base, token)) for client in (first, second) for _ in range(3)]
                def saturated():
                    rows = sql("SELECT application_name,count(*) FROM pg_stat_activity WHERE application_name IN ('web-a','web-b') GROUP BY application_name")
                    counts = dict((name, int(count)) for name, count in (line.split('|') for line in rows.splitlines() if line))
                    return counts if counts == {'web-a': 2, 'web-b': 2} else False
                counts = wait_for(saturated, 'The two configured pools did not saturate at two connections each')
                assert not any(future.done() for future in futures)
            assert all(future.result(timeout=30)['grounded'] is False for future in futures)
        passed('database pool budget across web and worker roles', [292],
               configured_processes=3, max_connections_each=2, configured_total_upper_bound=6, observed_web_counts=counts,
               worker_note='The checkpoint worker uses Redis; its PostgreSQL pool remains unused')
        for deadline, expected in ((20, 200), (2, 503)):
            name, client = start_web('drain-' + str(deadline), overrides={'SERVER_SHUTDOWN_TIMEOUT': str(deadline)})
            with ThreadPoolExecutor(max_workers=1) as executor:
                with table_lock():
                    future = executor.submit(client.request, '/api/rag-answers',
                                             {'text': 'Explain routing', 'framework_version': 'not-indexed'}, expected, 30)
                    wait_for(lambda: sql(f"SELECT count(*) FROM pg_stat_activity WHERE application_name='drain-{deadline}' AND wait_event_type='Lock'") == '1',
                             'The drain request did not reach its controlled database wait')
                    started = time.monotonic()
                    docker.command('kill', '--signal', 'TERM', name)
                    if deadline == 20:
                        time.sleep(0.3)
                        assert not future.done()
                    else:
                        future.result(timeout=8)
                        assert 1.5 <= time.monotonic() - started < 8
                future.result(timeout=10)
            assert docker.command('wait', name, timeout=10).stdout.strip() == '0'
            passed('graceful drain' if deadline == 20 else 'shutdown deadline returns 503', [291],
                   shutdown_timeout_seconds=deadline, response_status=expected)
        limited, client = start_web('limits', overrides={'SERVER_MAX_CONNECTIONS': '2'})
        address = urllib.parse.urlsplit(client.base)
        sockets = [socket.create_connection((address.hostname, address.port), timeout=3) for _ in range(2)]
        third = None
        try:
            time.sleep(0.2)
            third = socket.create_connection((address.hostname, address.port), timeout=3)
            third.sendall(b'GET /up HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n')
            third.settimeout(0.4)
            try:
                third.recv(4096)
                raise AssertionError('The third connection bypassed the configured limit')
            except socket.timeout:
                pass
            sockets[0].close()
            third.settimeout(3)
            assert b'200' in third.recv(4096).split(b'\r\n', 1)[0]
        finally:
            for connection in sockets + ([third] if third else []):
                connection.close()
        passed('native server connection cap boundary', [294], connection_limit=2)
        proxy_config = Path(directory) / 'nginx.conf'
        proxy_config.write_text((ROOT / 'profiles/nginx-production.conf').read_text(encoding='utf-8')
                                .replace('client_header_timeout 10s', 'client_header_timeout 2s')
                                .replace('keepalive_timeout 60s', 'keepalive_timeout 2s'), encoding='utf-8')
        proxy_port = free_port()
        proxy = docker.start('proxy', 'nginx:stable',
                             extra=['--publish', f'127.0.0.1:{proxy_port}:8080', '--mount',
                                    f'type=bind,source={proxy_config},target=/etc/nginx/nginx.conf,readonly'])
        proxy_client = Client(f'http://127.0.0.1:{proxy_port}')
        def proxy_ready():
            try:
                proxy_client.request('/up')
                return True
            except (OSError, AssertionError):
                return False
        wait_for(proxy_ready, 'The local reverse proxy did not become ready')
        with socket.create_connection(('127.0.0.1', proxy_port), timeout=3) as idle:
            idle.sendall(b'GET /up HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n')
            response = http.client.HTTPResponse(idle)
            response.begin()
            assert response.status == 200
            response.read()
            response.close()
            started = time.monotonic()
            idle.settimeout(5)
            assert idle.recv(1) == b''
            idle_elapsed = time.monotonic() - started
            assert 1.0 <= idle_elapsed < 5
        with socket.create_connection(('127.0.0.1', proxy_port), timeout=3) as incomplete:
            incomplete.sendall(b'GET /up HTTP/1.1\r\nHost: localhost\r\n')
            incomplete.settimeout(5)
            response = incomplete.recv(4096)
            assert b'408' in response.split(b'\r\n', 1)[0] or response == b''
        passed('reverse-proxy keep-alive and incomplete-header timeouts', [294],
               idle_timeout_seconds=2, observed_idle_close_seconds=round(idle_elapsed, 3),
               version_note='Laravel Rust 0.2.0 has no SERVER_IDLE_TIMEOUT option; Nginx enforces this boundary')
        probe = subprocess.run([sys.executable, str(ROOT / 'scripts/load-probe.py'), '--url', first.base,
                                '--output', str(logs / 'lesson295-latency.json')], capture_output=True, text=True, check=True)
        timings = json.loads(probe.stdout)
        assert timings['passed'] and len(timings['samples']) == 20
        passed('twenty-request local latency probe', [295], median_ms=timings['median_ms'], p95_ms=timings['p95_ms'])
        reverb_port = free_port()
        app_key, app_secret, app_id = secrets.token_hex(12), secrets.token_hex(24), 'course-production'
        reverb_env = {**env, 'REVERB_APP_ID': app_id, 'REVERB_APP_KEY': app_key, 'REVERB_APP_SECRET': app_secret,
                      'REVERB_SERVER_HOST': '0.0.0.0', 'REVERB_SERVER_PORT': '8080'}
        reverb = docker.start('reverb', args.image, reverb_env,
                              extra=['--publish', f'127.0.0.1:{reverb_port}:8080'], args=['./app', 'reverb:start'])
        def reverb_ready():
            try:
                with socket.create_connection(('127.0.0.1', reverb_port), timeout=1):
                    return True
            except OSError:
                return False
        wait_for(reverb_ready, 'Reverb did not become ready')
        ws = websocket.create_connection(f'ws://127.0.0.1:{reverb_port}/app/{app_key}?protocol=7&client=course-verifier&version=1.0&flash=false', timeout=10)
        try:
            assert json.loads(ws.recv())['event'] == 'pusher:connection_established'
            ws.send(json.dumps({'event': 'pusher:subscribe', 'data': {'channel': 'course.production'}}))
            assert json.loads(ws.recv())['event'] == 'pusher_internal:subscription_succeeded'
            body = json.dumps({'name': 'ProductionCheckpoint', 'channels': ['course.production'],
                               'data': json.dumps({'state': 'verified'})}).encode()
            path = f'/apps/{app_id}/events'
            parameters = {'auth_key': app_key, 'auth_timestamp': str(int(time.time())), 'auth_version': '1.0',
                          'body_md5': hashlib.md5(body).hexdigest()}
            query = urllib.parse.urlencode(sorted(parameters.items()))
            signature = hmac.new(app_secret.encode(), f'POST\n{path}\n{query}'.encode(), hashlib.sha256).hexdigest()
            request = urllib.request.Request(f'http://127.0.0.1:{reverb_port}{path}?{query}&auth_signature={signature}',
                                             data=body, headers={'Content-Type': 'application/json'})
            with urllib.request.urlopen(request, timeout=10) as response:
                assert response.status == 200
            event = json.loads(ws.recv())
            assert event['event'] == 'ProductionCheckpoint' and json.loads(event['data'])['state'] == 'verified'
        finally:
            ws.close()
        passed('service-enabled Reverb signed publish and WebSocket delivery', [290])
        if not args.skip_rollback:
            checkout = Path(directory) / 'rollback-checkout'
            checkout.mkdir()
            git, baseline_commit = snapshot_repository(checkout)
            catalog = checkout / 'resources/course-catalog.json'
            lessons = json.loads(catalog.read_text(encoding='utf-8'))
            original = next(row for row in lessons if int(row['id']) == 300)['title']
            next(row for row in lessons if int(row['id']) == 300)['title'] = original + ' [rollback candidate]'
            catalog.write_text(json.dumps(lessons, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
            git('add', 'resources/course-catalog.json')
            git('commit', '-m', 'Isolated observable rollback candidate')
            candidate_commit = git('rev-parse', 'HEAD')
            candidate_image = docker.prefix + ':candidate'
            rollback_image = docker.prefix + ':rollback'
            docker.images.extend([candidate_image, rollback_image])
            docker.build(checkout, candidate_image, 'rollback-candidate')
            migrations_before = sql('SELECT count(*) FROM migrations')
            docker.run(candidate_image, env, './app', 'migrate', '--force')
            candidate, candidate_client = start_web('candidate', candidate_image)
            assert candidate_client.request('/api/catalog/300')['title'] == original + ' [rollback candidate]'
            docker.command('stop', '--time', '25', candidate)
            git('switch', '--detach', 'known-good')
            assert git('rev-parse', 'HEAD') == baseline_commit
            docker.build(checkout, rollback_image, 'rollback-known-good')
            restored, restored_client = start_web('rollback', rollback_image)
            assert restored_client.request('/api/catalog/300')['title'] == original
            assert sql('SELECT count(*) FROM migrations') == migrations_before
            assert rag(restored_client)['grounded'] is False
            cached = docker.command('exec', restored, './app', 'course:checkpoint-status', 'shared')
            assert 'across-replicas' in cached.stdout + cached.stderr
            passed('known-good Git checkout rebuilt and rolled back against unchanged schema', [296],
                   baseline_commit=baseline_commit, candidate_commit=candidate_commit,
                   observed_candidate_title_changed=True, original_title_restored=True,
                   shared_cache_preserved=True, migration_rows_preserved=True)
        record['rollback_executed'] = not args.skip_rollback
    record['passed'] = True
    record['cleanup'] = 'Owned containers, anonymous volumes, network, candidate images, Git checkout and generated credentials removed'
    args.output.write_text(json.dumps(record, indent=2) + '\n', encoding='utf-8')
    print(json.dumps(record), flush=True)

if __name__ == '__main__':
    main()
