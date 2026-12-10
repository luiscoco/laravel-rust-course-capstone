"""Owned local resources for the production lesson verifier."""
import base64
import http.cookiejar
import json
from pathlib import Path
import secrets
import socket
import subprocess
import time
import urllib.error
import urllib.request

def free_port():
    with socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        return listener.getsockname()[1]

def wait_for(check, description, timeout=60):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        result = check()
        if result:
            return result
        time.sleep(0.15)
    raise TimeoutError(description)

class Client:
    def __init__(self, base, token=''):
        self.base, self.token = base, token
        self.cookies = http.cookiejar.CookieJar()
        self.opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(self.cookies))

    def request(self, path, body=None, expected=200, timeout=30):
        headers = {'Connection': 'close', 'Authorization': 'Bearer ' + self.token}
        if body is not None:
            headers['Content-Type'] = 'application/json'
        request = urllib.request.Request(self.base + path, headers=headers,
                                         data=None if body is None else json.dumps(body).encode())
        try:
            response = self.opener.open(request, timeout=timeout)
        except urllib.error.HTTPError as error:
            response = error
        with response:
            raw = response.read().decode()
            assert response.status == expected, (path, response.status, raw[:700])
            return json.loads(raw) if response.headers.get('Content-Type', '').startswith('application/json') else raw

class Docker:
    def __init__(self, logs, temporary):
        self.logs, self.temporary = Path(logs), Path(temporary)
        self.prefix = 'course-production-' + secrets.token_hex(4)
        self.containers = []
        self.images = []
        self.sequence = 0

    def command(self, *args, check=True, timeout=120):
        result = subprocess.run(['docker', *map(str, args)], capture_output=True, text=True, timeout=timeout)
        if check and result.returncode:
            raise RuntimeError(f'Docker {args[0]} failed: {result.stdout}\n{result.stderr}')
        return result

    def __enter__(self):
        self.command('network', 'create', self.prefix)
        return self

    def environment(self, env):
        self.sequence += 1
        path = self.temporary / f'private-runtime-{self.sequence}.env'
        path.write_text(''.join(f'{name}={value}\n' for name, value in env.items()), encoding='utf-8')
        return path

    def start(self, role, image, env=None, extra=(), args=()):
        name = self.prefix + '-' + role
        self.containers.append(name)
        flags = ['--env-file', str(self.environment(env))] if env else []
        self.command('run', '--detach', '--name', name, '--network', self.prefix, *flags, *extra, image, *args)
        return name

    def run(self, image, env, *args):
        return self.command('run', '--rm', '--network', self.prefix, '--env-file', self.environment(env), image, *args)

    def logs_text(self, name):
        result = self.command('logs', name, check=False)
        return result.stdout + result.stderr

    def build(self, context, image, label):
        with (self.logs / f'{label}-build.log').open('w', encoding='utf-8') as output:
            result = subprocess.run(['docker', 'build', '--progress=plain', '--tag', image, str(context)],
                                    stdout=output, stderr=output, timeout=1800)
        if result.returncode:
            raise RuntimeError(f'Build failed; inspect {label}-build.log')

    def __exit__(self, *_):
        for name in reversed(self.containers):
            (self.logs / f'{name}.log').write_text(self.logs_text(name), encoding='utf-8')
            self.command('rm', '--force', '--volumes', name, check=False)
        self.command('network', 'rm', self.prefix, check=False)
        for image in self.images:
            self.command('image', 'rm', image, check=False)

def production_env(base, database, redis, token):
    return {'APP_ENV': 'production', 'APP_DEBUG': 'false', 'APP_URL': base, 'APP_NAME': 'Course production lab',
            'APP_KEY': 'base64:' + base64.b64encode(secrets.token_bytes(32)).decode(), 'APP_PREVIOUS_KEYS': '',
            'COURSE_API_TOKEN': token, 'SERVER_HOST': '0.0.0.0', 'SERVER_PORT': '8000',
            'SERVER_SHUTDOWN_TIMEOUT': '20', 'SERVER_MAX_CONNECTIONS': '1024',
            'DB_CONNECTION': 'postgres', 'DATABASE_URL': database, 'DB_MAX_CONNECTIONS': '2',
            'REDIS_URL': redis, 'CACHE_PREFIX': 'course_production_', 'SESSION_DRIVER': 'redis',
            'CACHE_STORE': 'redis', 'QUEUE_CONNECTION': 'redis', 'WORKFLOW_STORE': 'database',
            'BROADCAST_CONNECTION': 'log', 'MAIL_MAILER': 'log', 'SMS_SENDER': 'log',
            'INERTIA_SSR': 'false', 'OTEL_SDK_DISABLED': 'true', 'RUST_LOG': 'info', 'LOG_CHANNEL': 'stderr',
            'OPENAI_API_KEY': '', 'OPENAI_MODEL': 'unused-in-local-production-checks',
            'EMBEDDING_MODEL': 'text-embedding-3-small'}
