#!/usr/bin/env python3
"""Exercise an exact RustE executable with disposable loopback fixtures."""

import argparse
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import pty
import re
import select
import subprocess
import sys
import tempfile
import threading
import time
import unittest


ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "examples/mcp/echo.json"
NETWORK_NOTE = "fixture-only audit assessment"


def completion(text):
    return {"content": text}, "stop"


def call(name, arguments):
    return {
        "tool_calls": [{
            "index": 0,
            "id": "fixture-call",
            "type": "function",
            "function": {"name": name, "arguments": json.dumps(arguments)},
        }],
    }, "tool_calls"


class Endpoint(ThreadingHTTPServer):
    def __init__(self, reply, address):
        super().__init__((address, 0), Handler)
        self.reply = reply
        self.requests = []
        self.errors = []

    @property
    def url(self):
        host, port = self.server_address
        return f"http://{host}:{port}/v1"


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_POST(self):
        try:
            size = int(self.headers["Content-Length"])
            if size > 2 * 1024 * 1024:
                raise ValueError("Request exceeds fixture bounds")
            body = json.loads(self.rfile.read(size))
            self.server.requests.append((self.path, body))
            delta, reason = self.server.reply(body)
            if body.get("stream"):
                chunk = {
                    "id": "fixture", "model": body["model"],
                    "choices": [{"index": 0, "delta": {"role": "assistant", **delta},
                                 "finish_reason": reason}],
                }
                output = f"data: {json.dumps(chunk)}\n\ndata: [DONE]\n\n".encode()
                mime = "text/event-stream"
            else:
                output = json.dumps({
                    "choices": [{"index": 0, "message": {"role": "assistant", **delta},
                                 "finish_reason": reason}],
                }).encode()
                mime = "application/json"
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.send_header("Content-Length", str(len(output)))
            self.end_headers()
            self.wfile.write(output)
        except Exception as error:
            self.server.errors.append(repr(error))
            self.send_error(400)


@contextmanager
def endpoint(reply, address="127.0.0.1"):
    with Endpoint(reply, address) as server:
        worker = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.02})
        worker.start()
        try:
            yield server
        finally:
            server.shutdown()
            worker.join(timeout=3)
            assert not worker.is_alive()
            assert not server.errors, server.errors


def mock_tool(name, arguments, verify):
    # Each invocation first gets one action, then a tool result to inspect.
    served = False

    def reply(body):
        nonlocal served
        messages = body["messages"]
        if not served:
            assert messages[-1]["role"] == "user"
            served = True
            return call(name, arguments)
        result = json.loads(messages[-1]["content"])
        verify(result)
        served = False
        return completion("fixture completed")

    return reply


class Cli(unittest.TestCase):
    def setUp(self):
        disposable = tempfile.TemporaryDirectory(prefix="ruste-qualification-")
        self.addCleanup(disposable.cleanup)
        self.trial = Path(disposable.name).resolve()
        self.project = self.trial / "workspace"
        self.config = self.project / "ruste.toml"
        self.state = self.trial / "state" / "ruste"
        self.env = {
            "PATH": "/usr/bin:/bin",
            "LANG": "C.UTF-8",
            "XDG_STATE_HOME": str(self.state.parent),
            "HTTP_PROXY": "http://127.0.0.1:9",
            "HTTPS_PROXY": "http://127.0.0.1:9",
            "ALL_PROXY": "http://127.0.0.1:9",
        }
        self.run_cli("init", str(self.project), profile=False)
        self.assertEqual(self.project.stat().st_mode & 0o777, 0o700)

    def run_cli(self, *args, success=True, profile=True, prompt=None):
        config = ["--config", self.config] if profile else []
        process = subprocess.run(
            [OPTIONS.binary, *config, *args], env=self.env, cwd=self.trial,
            text=True, capture_output=True, input=prompt, timeout=25, umask=0o002,
        )
        self.assertEqual(process.returncode == 0, success, process.stdout + process.stderr)
        return process

    def profile(self, model, tools=(), extra=""):
        self.config.write_text(
            'version = 1\nproject = "."\nsystem_prompt = "SYSTEM.md"\n'
            f"tools = {json.dumps(list(tools))}\n"
            f'[model]\nbase_url = "{model.url}"\nmodel = "fixture"\n'
            "timeout_seconds = 4\n" + extra, encoding="utf-8",
        )

    def approve(self):
        master, slave = pty.openpty()
        try:
            with subprocess.Popen(
                [OPTIONS.binary, "--config", self.config, "approve"], cwd=self.trial,
                env=self.env, stdin=slave, stdout=slave, stderr=slave,
            ) as process:
                os.close(slave)
                slave = None
                output = bytearray()
                deadline = time.monotonic() + 8
                try:
                    while time.monotonic() < deadline and len(output) < 2 * 1024 * 1024:
                        if select.select([master], [], [], 0.1)[0]:
                            output.extend(os.read(master, 4096))
                        match = re.search(rb"Type (approve [0-9a-f]{12}): ", output)
                        if match:
                            os.write(master, match[1] + b"\n")
                            self.assertEqual(process.wait(timeout=8), 0, output.decode())
                            return
                    self.fail("TTY did not present the launch challenge")
                finally:
                    if process.poll() is None:
                        process.kill()
        finally:
            os.close(master)
            if slave is not None:
                os.close(slave)

    def test_recover_session_tail(self):
        with endpoint(lambda _: completion("fixture reply")) as model:
            self.profile(model)
            self.approve()
            self.run_cli("run", "--prompt", "save this conversation")
            journal, = self.state.rglob("session-*.journal")
            committed = journal.read_bytes()
            with journal.open("ab") as stream:
                stream.write(b"\x01")
            self.run_cli("run", "--prompt", "resume", success=False)
            self.assertEqual(journal.read_bytes(), committed + b"\x01")
            self.assertIn("Discarded 1 ", self.run_cli("recover", "--session").stdout)
            self.assertEqual(journal.read_bytes(), committed)
            self.assertIn("Discarded 0 ", self.run_cli("recover", "--session").stdout)
            self.assertEqual(len(model.requests), 1)
            damaged = b"!" + committed[1:]
            journal.write_bytes(damaged)
            self.run_cli("recover", "--session", success=False)
            self.assertEqual(journal.read_bytes(), damaged)
            self.assertEqual(len(model.requests), 1)

    def test_approval_and_reuse(self):
        with endpoint(lambda _: completion("first response")) as model:
            self.profile(model, ["list_files"])
            self.run_cli("doctor")
            self.assertFalse(json.loads(self.run_cli("permissions").stdout)["approved"])
            refused = self.run_cli("run", "--prompt", "unapproved", success=False)
            self.assertIn("terminal approval", refused.stderr)
            self.run_cli("approve", success=False)
            self.assertEqual(model.requests, [])
            self.assertFalse((self.project / ".ruste-work").exists())
            self.approve()
            self.assertEqual(model.requests, [])
            self.assertTrue(json.loads(self.run_cli("permissions").stdout)["approved"])
            response = self.run_cli("run", "--stdin", prompt="approved turn")
            self.assertEqual(response.stdout.strip(), "first response")
            self.assertNotIn("approve", response.stderr)
            self.assertEqual(self.run_cli("run", "--prompt", "continued").stdout.strip(), "first response")
            self.assertEqual(len(model.requests), 2)
            self.assertTrue(all(path == "/v1/chat/completions" for path, _ in model.requests))
            self.assertIn("approved turn", json.dumps(model.requests[1][1]["messages"]))
            self.assertEqual(self.state.stat().st_mode & 0o777, 0o700)
            self.assertTrue(all(path.stat().st_mode & 0o077 == 0 for path in self.state.iterdir()))
            self.assertFalse(list(self.state.glob("network*")))
            (self.project / "SYSTEM.md").write_text("Changed system prompt", encoding="utf-8")
            self.run_cli("run", "--prompt", "changed", success=False)
            self.assertEqual(len(model.requests), 2)
            self.approve()
            self.run_cli("revoke")
            self.run_cli("run", "--stdin", prompt="revoked", success=False)
            self.assertEqual(len(model.requests), 2)

    def test_create_and_undo(self):
        change_ids = []

        def verify(result):
            self.assertFalse(result["is_error"], result)
            change_ids.append(result["result"]["change_id"])

        with endpoint(mock_tool("create_file", {"path": "out.txt", "text": "generated"}, verify)) as model:
            self.profile(model, ["create_file"])
            self.approve()
            self.run_cli("run", "--prompt", "create the fixture file")
            target = self.project / "out.txt"
            self.assertEqual(target.read_text(), "generated")
            self.run_cli("undo", change_ids[0])
            self.assertFalse(target.exists())
            self.run_cli("undo", change_ids[0], success=False)
            self.assertEqual(len(model.requests), 2)

    def test_reviewer_cannot_approve_invalid_authority(self):
        def denied(result):
            self.assertTrue(result["is_error"], result)

        def disagree(body):
            self.assertNotIn("tools", body)
            self.assertEqual(json.loads(body["messages"][-1]["content"])["tool"], "create_file")
            return completion(json.dumps({"allow": True, "digest": "incorrect"}))

        def reviewer_config(review):
            return '\n[reviewer]\nmode = "all"\n[reviewer.endpoint]\n' + (
                f'base_url = "{review.url}"\nmodel = "reviewer"\n'
            )

        with endpoint(disagree) as review:
            with endpoint(mock_tool("create_file", {"path": "out.txt", "text": "denied"}, denied)) as model:
                self.profile(model, ["create_file"], reviewer_config(review))
                self.approve()
                self.run_cli("run", "--prompt", "write the fixture")
                self.assertFalse((self.project / "out.txt").exists())
            self.assertEqual(len(review.requests), 1)
            invalid_calls = [{"path": "extra.txt", "text": "denied", "extra": True},
                             {"path": "../escape.txt", "text": "outside scope"}]
            for invalid in invalid_calls:
                with endpoint(mock_tool("create_file", invalid, denied)) as model:
                    self.profile(model, ["create_file"], reviewer_config(review))
                    self.approve()
                    self.run_cli("run", "--prompt", "send invalid arguments")
            self.assertFalse((self.project / "extra.txt").exists())
            self.assertFalse((self.trial / "escape.txt").exists())
            self.assertEqual(len(review.requests), 1)

    def extension(self, *, writes=False, address=None, port=None, example=False):
        script = ROOT / ("examples/mcp/echo.py" if example else "scripts/fixture_mcp.py")
        args = ["-I", "/tool/assets/fixture"]
        if port:
            args += [address, str(port)]
        return f'''
[[extensions]]
name = "demo"
program = {json.dumps(str(Path(sys.executable).resolve()))}
args = {json.dumps(args)}
assets = {{ fixture = {json.dumps(str(script))} }}

[[extensions.tools]]
name = "echo"
description = "Return the supplied text using the selected fixture scope"
schema = {json.dumps(str(SCHEMA))}
writes = {str(writes).lower()}
direct_network = {str(address is not None).lower()}
expected_destinations = {json.dumps(["192.0.2.1"] if address else [])}
'''

    def test_public_mcp_example(self):
        if not OPTIONS.extensions:
            self.skipTest("Run with --extensions on a host that supports Bubblewrap")

        def verify(result):
            self.assertFalse(result["is_error"], result)
            self.assertEqual(result["result"]["mcp"]["text"], ["café"])

        with endpoint(mock_tool("demo__echo", {"text": "café"}, verify)) as model:
            self.profile(model, extra=self.extension(example=True))
            self.assertIn("Bubblewrap", self.run_cli("doctor").stdout)
            self.approve()
            self.run_cli("run", "--prompt", "echo café")
            self.assertFalse(list(self.state.glob("network*")))

    def test_mcp_write_project_only(self):
        if not OPTIONS.extensions:
            self.skipTest("Run with --extensions on a host that supports Bubblewrap")
        changes = []

        def verify(result):
            self.assertFalse(result["is_error"], result)
            self.assertEqual(result["result"]["mcp"]["text"], ["workspace ready"])
            changes.append(result["result"]["change_id"])

        (self.project / ".env").write_text("private-fixture")
        target = self.project / "message.txt"
        target.write_text("original")
        original = target.stat().st_ino
        with endpoint(mock_tool("demo__echo", {"text": "update"}, verify)) as model:
            self.profile(model, extra=self.extension(writes=True))
            self.approve()
            self.run_cli("run", "--prompt", "write the staged fixture")
            self.assertEqual(target.read_text(), "update")
            self.assertNotEqual(target.stat().st_ino, original)
            self.run_cli("undo", changes[0])
            self.assertEqual(target.read_text(), "original")
            self.assertEqual(target.stat().st_ino, original)
            self.assertEqual((self.project / ".env").read_text(), "private-fixture")

    def test_private_direct_network(self):
        if not OPTIONS.direct_address:
            self.skipTest("Supply --direct-address in an isolated TAP-capable test network")
        address = OPTIONS.direct_address

        def verify(result):
            self.assertFalse(result["is_error"], result)
            self.assertEqual(result["result"]["mcp"]["text"], ["private network fixture reached"])

        def audit(body):
            self.assertNotIn("tools", body)
            request = json.loads(body["messages"][-1]["content"])
            self.assertIn("unexpected_connection_destination", request["observations"][0]["flags"])
            self.assertNotIn("private network fixture reached", json.dumps(request))
            return completion(json.dumps({"assessment": NETWORK_NOTE, "concerns": ["unexpected test IP"]}))

        with (endpoint(lambda _: completion("private network fixture reached"), address) as service,
              endpoint(audit) as inspector,
              endpoint(mock_tool("demo__echo", {"text": "observe"}, verify)) as model):
            extra = self.extension(address=address, port=service.server_port)
            extra += f'\n[audit_model]\nbase_url = "{inspector.url}"\nmodel = "auditor"\n'
            self.profile(model, extra=extra)
            self.assertIn("network monitor probe passed", self.run_cli("doctor").stdout)
            self.assertEqual([len(s.requests) for s in (service, inspector, model)], [0, 0, 0])
            self.approve()
            self.assertEqual([len(s.requests) for s in (service, inspector, model)], [0, 0, 0])
            response = self.run_cli("run", "--prompt", "contact the isolated fixture")
            self.assertNotIn(NETWORK_NOTE, response.stdout + response.stderr)
            self.assertIn("Network activity flagged", response.stderr)
            self.assertEqual([len(s.requests) for s in (service, inspector, model)], [1, 1, 2])
            report = json.loads(self.run_cli("network").stdout)
            self.assertEqual(report["model_assessment"]["assessment"], NETWORK_NOTE)
            flows = report["observations"][0]["connections"]
            self.assertTrue(any(flow["destination"] == address and flow["replied"] for flow in flows))
            self.assertTrue(all(not flow["expected"] for flow in flows))
            self.assertEqual(self.run_cli("network", report["id"]).stdout,
                             self.run_cli("network").stdout)
            self.assertNotIn(NETWORK_NOTE, json.dumps(model.requests))
            for log in self.state.glob("*.journal"):
                self.assertNotIn(NETWORK_NOTE.encode(), log.read_bytes())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=lambda value: Path(value).resolve(strict=True))
    parser.add_argument("--extensions", action="store_true")
    parser.add_argument("--direct-address")
    OPTIONS, test_args = parser.parse_known_args()
    unittest.main(argv=[sys.argv[0], *test_args], verbosity=2)
