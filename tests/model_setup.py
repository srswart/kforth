"""Exercise native setup using a loopback LM Studio catalog and synthetic key variables."""
import argparse
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import subprocess
import tempfile
import threading
import tomllib

SECRET = "synthetic-private-value"


class Catalog(BaseHTTPRequestHandler):
    def do_GET(self):
        self.server.requests.append((self.path, self.headers.get("Authorization")))
        if self.path == "/api/v1/models":
            body = {"models": [
                {"type": "llm", "key": "vendor/a", "loaded_instances": [{"id": "chat-a"}]},
                {"type": "llm", "key": "vendor/b", "loaded_instances": []},
                {"type": "embedding", "key": "embed"},
            ]}
        elif self.path == "/v1/models":
            body = {"data": [{"id": "chat-a"}, {"id": "embed"}]}
        else:
            self.send_error(404)
            return
        self.send_response(200)
        self.end_headers()
        self.wfile.write(json.dumps(body).encode())

    def log_message(self, *args):
        pass


def exercise(binary, project, server):
    env = os.environ.copy()
    for key in ("ANTHROPIC_API_KEY", "OPENAI_API_KEY", "LM_STUDIO_KEY", "KFORTH_MODEL_TRUST"):
        env.pop(key, None)
    env["OPENAI_API_KEY"] = SECRET
    config = project / "kforth.solve.toml"

    def run(args, inputs="", success=True):
        result = subprocess.run([binary, *args], input=inputs, env=env, cwd=project,
                                text=True, capture_output=True, timeout=12)
        output = result.stdout + result.stderr
        assert SECRET not in output
        assert (result.returncode == 0) == success, output
        if config.exists():
            assert SECRET not in config.read_text()
        return output

    run(["init"])
    assert list(tomllib.loads(config.read_text())["models"]) == ["openai"]
    assert not server.requests
    initial = "# keep my notes\n" + config.read_text()
    config.write_text(initial)
    setup = ["model", "setup", "--port", str(server.server_port)]
    output = run(setup)
    assert "OPENAI_API_KEY set" in output and "ANTHROPIC_API_KEY missing" in output
    assert "downloaded" in output and "· loaded" in output and "embed" not in output
    assert config.read_text() == initial
    guidance = run([*setup, "--defaults"])
    saved = config.read_text()
    profiles = tomllib.loads(saved)["models"]
    assert saved.startswith(initial)
    assert "local-chat-a" in profiles and "local-vendor-b" in profiles
    assert profiles["local-chat-a"]["endpoint"].endswith(f":{server.server_port}/v1/chat/completions")
    assert "anthropic" not in profiles
    expected = {f"{p['provider']} {p['endpoint']} {p['model']} {p['key_env']}" for p in profiles.values()}
    marker = "export KFORTH_MODEL_TRUST='"
    assert guidance.count(marker) == 1
    assert set(guidance.split(marker)[1].split("'")[0].splitlines()) == expected
    run([*setup, "--defaults"])
    assert config.read_text() == saved
    run(setup, "anthropic\nmy-custom-model\nwork\ncancel\n")
    assert config.read_text() == saved
    output = run(setup, "anthropic\nmy-custom-model\nwork\nyes\n")
    assert "ANTHROPIC_API_KEY" in output and "KFORTH_MODEL_TRUST" in output
    assert tomllib.loads(config.read_text())["models"]["work"]["model"] == "my-custom-model"
    assert "my-custom-model" in run(["model", "inspect", "work"])
    baseline = config.read_text()
    assert "already exists" in run(setup, "anthropic\nother\nwork\nyes\ncancel\n")
    assert config.read_text() == baseline
    for text in ('bad TOML [', 'provider="openai"\nendpoint="https://example.org"\nmodel="mine"\nkey_env="TEST_KEY"\n', '#' * 4097):
        config.write_text(text)
        run([*setup, "--defaults"], success=False)
        assert config.read_text() == text
    assert all(auth is None for _, auth in server.requests)
    assert {path for path, _ in server.requests} == {"/api/v1/models", "/v1/models"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    binary = parser.parse_args().binary.resolve()
    with tempfile.TemporaryDirectory() as directory, HTTPServer(("127.0.0.1", 0), Catalog) as server:
        server.requests = []
        worker = threading.Thread(target=server.serve_forever)
        worker.start()
        try:
            exercise(binary, Path(directory), server)
        finally:
            server.shutdown()
            worker.join()
    print("PASS model setup, local catalog states, credentials, safe merge and profile inspection")
