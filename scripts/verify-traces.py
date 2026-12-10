"""Verify native trace export against an owned local OpenTelemetry Collector."""
import argparse
import base64
from contextlib import contextmanager
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import re
import secrets
import subprocess
import tempfile
from threading import Thread
import urllib.error
import urllib.request

from production_support import Docker, free_port, wait_for

APP = Path(__file__).resolve().parents[1]
IMAGE = "otel/opentelemetry-collector:0.166.0"


def request(base, path, *, body=None, token="", trace_id=None, parent_id=None, expected=200):
    headers = {"Accept": "application/json", "Authorization": "Bearer " + token}
    if trace_id:
        headers["traceparent"] = f"00-{trace_id}-{parent_id}-01"
    if body is not None:
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(base + path, headers=headers,
        data=None if body is None else json.dumps(body).encode())
    try:
        response = urllib.request.urlopen(req, timeout=15)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        data = response.read()
        assert response.status == expected, (path, response.status)
        return json.loads(data) if data else None


def environment(base, database, gate, auth, service):
    return {**os.environ, "APP_ENV": "local", "APP_DEBUG": "false", "APP_URL": base,
        "APP_KEY": "base64:" + base64.b64encode(secrets.token_bytes(32)).decode(),
        "APP_PREVIOUS_KEYS": "", "SERVER_HOST": "127.0.0.1", "SERVER_PORT": base.rsplit(":", 1)[1],
        "DB_CONNECTION": "sqlite", "DATABASE_URL": f"sqlite://{database.as_posix()}?mode=rwc",
        "SESSION_DRIVER": "memory", "CACHE_STORE": "memory", "FEATURE_STORE": "memory",
        "QUEUE_CONNECTION": "sync", "WORKFLOW_STORE": "memory", "MAIL_MAILER": "log",
        "SMS_SENDER": "log", "SLACK_BOT_TOKEN": "", "RESEND_API_KEY": "", "TELNYX_KEY": "",
        "BROADCAST_CONNECTION": "log", "INERTIA_SSR": "false", "BCRYPT_ROUNDS": "4",
        "OPENAI_API_KEY": "", "OPENAI_MODEL": "unused-local-check", "SENTRY_DSN": "",
        "OTEL_SERVICE_NAME": service, "OTEL_SDK_DISABLED": "false", "OTEL_TRACES_EXPORTER": "otlp",
        "OTEL_TRACES_SAMPLER": "always_on", "OTEL_RESOURCE_ATTRIBUTES": "deployment.environment.name=course-test",
        "OTEL_EXPORTER_OTLP_ENDPOINT": gate, "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT": gate + "/v1/traces",
        "OTEL_EXPORTER_OTLP_HEADERS": "x-course-local-otlp=" + auth,
        "OTEL_EXPORTER_OTLP_TRACES_HEADERS": "x-course-local-otlp=" + auth,
        "LOG_CHANNEL": "stderr", "RUST_LOG": "info"}


@contextmanager
def running(binary, app, env, log):
    with log.open("w", encoding="utf-8") as output:
        process = subprocess.Popen([str(binary)], cwd=app, env=env, stdout=output, stderr=output,
                                  creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        try:
            def healthy():
                if process.poll() is not None:
                    raise RuntimeError("The isolated app exited; inspect " + log.name)
                try:
                    with urllib.request.urlopen(env["APP_URL"] + "/up", timeout=1) as response:
                        return response.status == 200
                except OSError:
                    return False
            wait_for(healthy, "The isolated app did not become ready")
            yield
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=10)


def spans(text, trace_id):
    result = []
    for block in re.split(r"(?m)^Span #\d+\s*$", text):
        trace = re.search(r"Trace ID\s*:\s*([0-9a-f]{32})", block)
        if not trace or trace.group(1) != trace_id:
            continue
        fields = {}
        for field in ("Name", "Parent ID", "ID", "Status code"):
            match = re.search(r"(?m)^\s*" + field + r"\s*:\s*(.*?)\s*$", block)
            fields[field] = match.group(1) if match else ""
        result.append(fields)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="Capstone binary built with observability")
    parser.add_argument("--services-binary", type=Path, help="Optional App 03 binary built with observability")
    parser.add_argument("--date", default=datetime.now().astimezone().date().isoformat(), help="Report date in the operator's timezone")
    args = parser.parse_args()
    binary = args.binary.resolve()
    assert binary.is_file(), "Build the capstone with --features observability first"
    if args.services_binary:
        args.services_binary = args.services_binary.resolve()
        assert args.services_binary.is_file()
    logs = APP / "validation-logs"
    logs.mkdir(exist_ok=True)
    checks = []
    auth = secrets.token_urlsafe(24)
    accepted = []
    rejected = []
    with tempfile.TemporaryDirectory(prefix="course-otlp-") as temporary:
        data = Path(temporary)
        with Docker(logs, data) as docker:
            collector_port = free_port()
            config = data / "collector.yaml"
            config.write_text("""receivers:
  otlp:
    protocols:
      http:
        endpoint: 0.0.0.0:4318
exporters:
  debug:
    verbosity: detailed
service:
  pipelines:
    traces:
      receivers: [otlp]
      exporters: [debug]
""", encoding="utf-8")
            collector = docker.start("traces", IMAGE, extra=["--publish", f"127.0.0.1:{collector_port}:4318",
                "--mount", f"type=bind,source={config},target=/etc/otelcol/config.yaml,readonly"])
            wait_for(lambda: "Everything is ready" in docker.logs_text(collector), "Collector did not start")

            class Gate(BaseHTTPRequestHandler):
                def log_message(self, *_):
                    pass

                def do_POST(self):
                    if self.path != "/v1/traces" or self.headers.get("x-course-local-otlp") != auth:
                        rejected.append(True)
                        self.send_response(401)
                        self.end_headers()
                        return
                    body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
                    headers = {"Content-Type": self.headers.get("Content-Type", "application/x-protobuf")}
                    if self.headers.get("Content-Encoding"):
                        headers["Content-Encoding"] = self.headers["Content-Encoding"]
                    req = urllib.request.Request(f"http://127.0.0.1:{collector_port}/v1/traces",
                        data=body, headers=headers)
                    with urllib.request.urlopen(req, timeout=10) as response:
                        payload = response.read()
                        accepted.append(response.status)
                        self.send_response(response.status)
                        self.send_header("Content-Type", response.headers.get("Content-Type", "application/x-protobuf"))
                        self.send_header("Content-Length", str(len(payload)))
                        self.end_headers()
                        self.wfile.write(payload)

            gate = ThreadingHTTPServer(("127.0.0.1", 0), Gate)
            thread = Thread(target=gate.serve_forever, daemon=True)
            thread.start()
            gate_url = f"http://127.0.0.1:{gate.server_port}"
            try:
                request(gate_url, "/v1/traces", body={}, expected=401)
                checks.append("local receiver refuses unauthenticated exports")
                token = secrets.token_urlsafe(24)
                base = f"http://127.0.0.1:{free_port()}"
                env = environment(base, data / "capstone.sqlite", gate_url, auth, "course-capstone-trace-check")
                env["COURSE_API_TOKEN"] = token
                good_trace, bad_trace = secrets.token_hex(16), secrets.token_hex(16)
                good_parent, bad_parent = secrets.token_hex(8), secrets.token_hex(8)
                with running(binary, APP, env, logs / "trace-capstone-server.log"):
                    assert request(base, "/api/catalog/1", trace_id=good_trace, parent_id=good_parent)["id"] == 1
                    request(base, "/api/live-lessons/271/runs", body={}, token=token,
                            trace_id=bad_trace, parent_id=bad_parent, expected=500)

                    def capstone_exported():
                        text = docker.logs_text(collector)
                        good = spans(text, good_trace)
                        bad = spans(text, bad_trace)
                        root = next((s for s in bad if s["Name"] == "POST /api/live-lessons/{id}/runs"), None)
                        answer = next((s for s in bad if s["Name"] == "answer"), None)
                        return ("course-capstone-trace-check" in text
                            and any(s["Name"] == "GET /api/catalog/{id}" and s["Parent ID"] == good_parent for s in good)
                            and root and root["Parent ID"] == bad_parent and root["Status code"] == "Error"
                            and answer and answer["Parent ID"] == root["ID"])
                    wait_for(capstone_exported, "Capstone correlated traces did not reach the collector")
                checks.extend(["capstone successful request exports its supplied trace context",
                               "lesson 271 domain span is a child of the failed HTTP request",
                               "missing provider key produces a traced failure without a paid model call"])
                if args.services_binary:
                    services = APP.parent / "03-services-automation"
                    base = f"http://127.0.0.1:{free_port()}"
                    env = environment(base, data / "services.sqlite", gate_url, auth, "course-services-trace-check")
                    with (logs / "trace-services-setup.log").open("w", encoding="utf-8") as output:
                        for command in ("migrate", "db:seed"):
                            subprocess.run([str(args.services_binary), command], cwd=services, env=env,
                                           stdout=output, stderr=output, check=True, timeout=120)
                    trace, parent = secrets.token_hex(16), secrets.token_hex(8)
                    with running(args.services_binary, services, env, logs / "trace-services-server.log"):
                        assert request(base, "/api/labs/212/runs", body={}, trace_id=trace, parent_id=parent)["titles"]

                        def services_exported():
                            observed = spans(docker.logs_text(collector), trace)
                            names = {span["Name"] for span in observed}
                            return {"POST /api/labs/{id}/runs", "published_titles", "cache.get"} <= names
                        wait_for(services_exported, "Services lesson 212 spans did not reach the collector")
                    checks.append("lesson 212 exports correlated HTTP, domain and cache spans")
                (logs / "trace-collector.log").write_text(docker.logs_text(collector), encoding="utf-8")
                assert accepted and all(status == 200 for status in accepted)
                assert len(rejected) == 1
                checks.append("application exporters supply the configured OTLP authentication header")
            finally:
                gate.shutdown()
                gate.server_close()
                thread.join(timeout=5)
    result = {"passed": True, "date": args.date,
        "checks": checks, "collector_image": IMAGE, "accepted_export_batches": len(accepted),
        "unauthenticated_exports_rejected": len(rejected), "paid_model_calls": 0,
        "hosted_trace_delivery_verified": False, "private_env_modified": False,
        "cleanup": "Owned apps, receiver, collector, network and temporary databases removed",
        "limit": "Lesson 271 export uses its deliberate missing-key failure path; successful tool execution is covered by the HTTP-fake application test"}
    (logs / "trace-export.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
