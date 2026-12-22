"""Runs every example from examples/index.json against a local mock of the CapMonster Cloud API.

No real network calls and no API key are needed. The check works on a temporary COPY of the crate:
  * the SDK there has three substitutions only: DEFAULT_SERVICE_URL points to the mock and the two polling
    pauses are 0 (see patch_sdk);
  * every example (as is, and with its commented own-proxy block uncommented, as examples/<name>_proxy.rs)
    is built from that copy with `cargo build --examples` and started with CAPMONSTER_API_KEY=test-key.
    The build reuses the target/ directory of the checkout (dependencies are cached there).
The mock validates every createTask body: client key, non-empty task type, no null/"undefined" values,
a valid websiteURL, proxy address and port next to proxyType (and the proxy itself in the own-proxy run).
The example must print the solution it got (a line other than "Balance:" that contains the mock values).
image.png, which the ImageToText example expects from the user, is created as a dummy.

Run from the repository root with Rust installed: python3 .github/scripts/run_examples.py
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse

ROOT = pathlib.Path(__file__).resolve().parents[2]
errors = []
created = []
problems = []


def validate_request(body):
    found = []
    if not isinstance(body.get("clientKey"), str) or not body["clientKey"]:
        found.append("clientKey is missing")
    task = body.get("task")
    if not isinstance(task, dict):
        return found + ["task is missing"]
    if not isinstance(task.get("type"), str) or not task["type"]:
        found.append("task.type is missing")
    if len(task) < 2:
        found.append(f"task {task.get('type')} has no parameters")

    def walk(value, where):
        if value is None or value in ("null", "undefined", "[object Object]"):
            found.append(f"{where} = {value!r}")
        elif isinstance(value, list):
            for i, item in enumerate(value):
                walk(item, f"{where}[{i}]")
        elif isinstance(value, dict):
            for key, item in value.items():
                walk(item, f"{where}.{key}")

    walk(task, "task")
    if "websiteURL" in task:
        parsed = urlparse(str(task["websiteURL"]))
        if parsed.scheme not in ("http", "https") or not parsed.netloc:
            found.append(f"websiteURL is not a valid http(s) URL: {task['websiteURL']!r}")
    if "proxyType" in task:
        for field in ("proxyAddress", "proxyPort"):
            if not task.get(field):
                found.append(f"proxyType is set but {field} is missing")
    return found


class MockApi(BaseHTTPRequestHandler):
    def do_POST(self):  # noqa: N802
        raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        route = self.path.split("?")[0]
        body = {"errorId": 0}
        if route == "/getBalance":
            body = {"errorId": 0, "balance": 1.23}
        elif route == "/createTask":
            parsed = json.loads(raw)
            created.append(parsed)
            problems.extend(validate_request(parsed))
            body = {"errorId": 0, "taskId": 1}
        elif route == "/getTaskResult":
            body = {"errorId": 0, "status": "ready", "cost": 0.001,
                    "solution": {"token": "mock-token", "gRecaptchaResponse": "mock-token",
                                 "existing_token": "mock-existing-token", "captcha_voucher": "mock-voucher"}}
        payload = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, *args):
        pass


def patch_sdk(path, mock_url):
    text = path.read_text(encoding="utf-8")
    text, n1 = re.subn(r'DEFAULT_SERVICE_URL: &str = "[^"]*"', f'DEFAULT_SERVICE_URL: &str = "{mock_url}"', text)
    text, n2 = re.subn(r"sleep\(timeouts\.first_request_delay\)", "sleep(Duration::ZERO)", text)
    text, n3 = re.subn(r"sleep\(timeouts\.requests_interval\)", "sleep(Duration::ZERO)", text)
    if (n1, n2, n3) != (1, 1, 1):
        sys.exit("run_examples.py: src/client.rs changed, update the substitutions "
                 f"(service URL: {n1}, first delay: {n2}, interval: {n3})")
    path.write_text(text, encoding="utf-8")


def main():
    try:
        manifest = json.loads((ROOT / "examples/index.json").read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        sys.exit(f"examples/index.json is not valid JSON: {exc}")
    sources = sorted({pathlib.Path(v) for v in manifest.values() if isinstance(v, str) and (ROOT / v).is_file()})

    server = ThreadingHTTPServer(("127.0.0.1", 0), MockApi)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    mock_url = f"http://127.0.0.1:{server.server_address[1]}"
    target_dir = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))

    with tempfile.TemporaryDirectory() as tmp_name:
        tmp = pathlib.Path(tmp_name) / "crate"
        shutil.copytree(ROOT, tmp, ignore=shutil.ignore_patterns(".git", ".github", "target"))
        patch_sdk(tmp / "src/client.rs", mock_url)
        (tmp / "image.png").write_bytes(b"\x89PNG\r\n\x1a\n dummy")

        variants = {}  # label -> cargo example name
        for rel in sources:
            name = rel.stem
            text = (ROOT / rel).read_text(encoding="utf-8")
            if re.search(r"[\u0400-\u04FF]", text):
                errors.append(f"{rel}: contains Cyrillic text")
            variants[str(rel)] = name
            lines = text.splitlines()
            kept = [line for line in lines if line.strip() not in ("/*", "*/")]
            if len(kept) != len(lines):
                (tmp / "examples" / f"{name}_proxy.rs").write_text("\n".join(kept) + "\n", encoding="utf-8")
                variants[f"{rel} (own-proxy block uncommented)"] = f"{name}_proxy"

        env = {**os.environ, "CARGO_TARGET_DIR": str(target_dir), "CARGO_TERM_COLOR": "never"}
        build = subprocess.run(["cargo", "build", "--examples", "-q"], cwd=tmp, env=env, capture_output=True, text=True)
        if build.returncode != 0:
            sys.exit(f"examples do not build against the SDK:\n{build.stdout}{build.stderr[-3000:]}")

        runs = 0
        for label, binary in variants.items():
            created.clear()
            problems.clear()
            uncommented = label.endswith("uncommented)")
            try:
                done = subprocess.run([str(target_dir / "debug" / "examples" / binary)], cwd=tmp, timeout=60,
                                      env={**os.environ, "CAPMONSTER_API_KEY": "test-key"},
                                      capture_output=True, text=True)
            except subprocess.TimeoutExpired:
                errors.append(f"{label}: timed out")
                continue
            runs += 1
            solution = [line for line in done.stdout.splitlines() if not line.startswith("Balance:") and "mock-" in line]
            if done.returncode != 0:
                errors.append(f"{label}: exit {done.returncode}\n{(done.stdout + done.stderr)[-600:]}")
            elif not created or created[0].get("clientKey") != "test-key":
                errors.append(f"{label}: key is not taken from CAPMONSTER_API_KEY")
            elif problems:
                errors.append(f"{label}: invalid createTask request: {'; '.join(problems)}")
            elif uncommented and "proxyType" not in created[-1]["task"]:
                errors.append(f"{label}: own-proxy block is uncommented but the request has no proxy")
            elif not solution:
                errors.append(f"{label}: no solution was printed\n{done.stdout[-400:]}")
    server.shutdown()

    if errors:
        print("\n".join(errors))
        sys.exit(1)
    print(f"OK: {len(sources)} manifest examples, {runs} runs against the mock API")


main()
