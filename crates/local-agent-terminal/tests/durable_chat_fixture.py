"""Real PTY/loopback fixture for the independent durable console, not model accuracy."""
from contextlib import ExitStack, contextmanager
import fcntl
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import pty
import re
import select
import selectors
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time

TOKEN = 'synthetic-terminal-fixture-only'
MATH_TEXT = r'Math $x^2$ and \(\alpha\).'
TABLE_TEXT = '| Name | Score |\n| --- | ---: |\n| Ada | 12 |'
CODE_TEXT = '```rust\nlet answer = 42; // kept\n```'
requests = []
blocked = threading.Event()
release = threading.Event()


def run_piped(command, timeout=5, limit=65536):
    """Bound the nonterminal startup check, including a child with closed pipes."""
    deadline = time.monotonic() + timeout
    process = subprocess.Popen(command, stdin=subprocess.DEVNULL,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C.UTF-8'})
    output = {'stdout': bytearray(), 'stderr': bytearray()}
    try:
        with selectors.DefaultSelector() as selector:
            selector.register(process.stdout, selectors.EVENT_READ, 'stdout')
            selector.register(process.stderr, selectors.EVENT_READ, 'stderr')
            while selector.get_map():
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise subprocess.TimeoutExpired(command, timeout)
                for key, _ in selector.select(remaining):
                    size = sum(map(len, output.values()))
                    data = os.read(key.fd, min(4096, limit + 1 - size))
                    if not data:
                        selector.unregister(key.fileobj)
                    else:
                        assert size + len(data) <= limit, 'Nonterminal fixture output limit exceeded'
                        output[key.data].extend(data)
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise subprocess.TimeoutExpired(command, timeout)
        status = process.wait(timeout=remaining)
        return subprocess.CompletedProcess(command, status, bytes(output['stdout']), bytes(output['stderr']))
    finally:
        try:
            if process.poll() is None:
                process.kill()
            process.wait(timeout=2)
        finally:
            process.stdout.close()
            process.stderr.close()


@contextmanager
def fixture_server():
    """Stop the owned accept loop on success and failure, with a bounded join."""
    with ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
        server.daemon_threads = True
        server.timeout = .1
        stopped = threading.Event()

        def serve():
            while not stopped.is_set():
                server.handle_request()

        thread = threading.Thread(target=serve, name='durable-chat-fixture-server', daemon=True)
        thread.start()
        try:
            yield server
        finally:
            release.set()
            stopped.set()
            thread.join(timeout=2)
            assert not thread.is_alive(), 'Fixture server did not stop'


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        assert self.path == '/v1/chat/completions'
        assert self.headers.get('Authorization') == 'Bearer ' + TOKEN
        size = int(self.headers['Content-Length'])
        assert 0 < size < 262144
        body = json.loads(self.rfile.read(size))
        assert body['model'] == 'terminal-fixture'
        requests.append(body)
        last = body['messages'][-1]
        if last['role'] == 'user' and last['content'] == 'blocked':
            self.send_response(200)
            self.send_header('Content-Type', 'text/event-stream')
            self.send_header('Connection', 'close')
            self.end_headers()
            self.wfile.write(b'data: {"choices":[{"index":0,"delta":{"content":"BLOCKED_FIXTURE"},"finish_reason":null}]}\n\n')
            self.wfile.flush()
            blocked.set()
            release.wait(30)
            return
        if last['role'] == 'tool':
            result = json.loads(last['content'])
            assert not result['is_error']
            delta = {'content': result['result']['echo'] + ' /quit \x1b[31m\u202e\n**MARKDOWN_FIXTURE**\n' + MATH_TEXT + '\n\n' + TABLE_TEXT + '\n\n' + CODE_TEXT}
            finish = 'stop'
        else:
            assert last['role'] == 'user'
            delta = {'tool_calls': [{'index': 0, 'id': 'echo-1', 'type': 'function',
                                    'function': {'name': 'echo', 'arguments': json.dumps({'text': last['content']})}}]}
            finish = 'tool_calls'
        data = ('data: ' + json.dumps({'choices': [{'index': 0, 'delta': delta, 'finish_reason': finish}]}) + '\n\ndata: [DONE]\n\n').encode()
        self.send_response(200)
        self.send_header('Content-Type', 'text/event-stream')
        self.send_header('Content-Length', str(len(data)))
        self.send_header('Connection', 'close')
        self.end_headers()
        self.wfile.write(data)


class Session:
    def __init__(self, command, no_color=False):
        self.master, self.slave = pty.openpty()
        self.process = None
        try:
            self.before = termios.tcgetattr(self.slave)
            fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack('HHHH', 32, 100, 0, 0))
            self.process = subprocess.Popen(command, stdin=self.slave, stdout=self.slave, stderr=self.slave,
                                            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C.UTF-8', 'LOCAL_AGENT_API_KEY': TOKEN,
                                                 **({'NO_COLOR': '1'} if no_color else {})})
        except BaseException:
            self.close()
            raise
        self.output = bytearray()

    def pump(self, timeout=0.05):
        if select.select([self.master], [], [], timeout)[0]:
            try:
                data = os.read(self.master, 65536)
            except OSError:
                data = b''
            self.output.extend(data)
            assert len(self.output) < 8 * 1024 * 1024

    def expect(self, text, after=0, timeout=15):
        deadline = time.monotonic() + timeout
        wanted = text.encode()
        while wanted not in self.output[after:]:
            self.pump()
            assert self.process.poll() is None, self.output[-12000:].decode(errors='replace')
            assert time.monotonic() < deadline, self.output[-12000:].decode(errors='replace')

    def send(self, data):
        marker = len(self.output)
        os.write(self.master, data)
        return marker

    def finish(self, success=True):
        deadline = time.monotonic() + 15
        while self.process.poll() is None:
            self.pump()
            assert time.monotonic() < deadline
        self.pump(0)
        assert (self.process.returncode == 0) == success, self.output[-12000:].decode(errors='replace')
        assert termios.tcgetattr(self.slave) == self.before, 'Terminal was not restored'
        assert TOKEN.encode() not in self.output
        self.close_terminal()

    def close_terminal(self):
        descriptors = self.master, self.slave
        self.master, self.slave = None, None
        for fd in descriptors:
            if fd is not None:
                os.close(fd)

    def close(self):
        try:
            if self.process is not None:
                if self.process.poll() is None:
                    self.process.kill()
                self.process.wait(timeout=2)
        finally:
            self.close_terminal()


def frames(path):
    data = path.read_bytes()
    assert data[:8] == b'LACJ\0\x02\r\n'
    rows, at, previous = [], 8, '0' * 64
    while at < len(data):
        size_bytes = data[at:at+8]
        assert len(size_bytes) == 8 and hashlib.sha256(size_bytes).digest() == data[at+8:at+40]
        size = int.from_bytes(size_bytes, 'big')
        assert 0 < size <= 16 * 1024 * 1024
        payload = data[at+40:at+40+size]
        digest = hashlib.sha256(payload).digest()
        assert digest == data[at+40+size:at+72+size] and data[at+72+size:at+80+size] == b'COMMIT1\n'
        row = json.loads(payload)
        assert row['sequence'] == len(rows) and row['previous'] == previous
        previous = digest.hex()
        rows.append((previous, row['record']))
        at += size + 80
    assert at == len(data)
    return rows


def check(binary):
    requests.clear()
    blocked.clear()
    release.clear()
    sessions = ExitStack()
    try:
        with fixture_server() as server, tempfile.TemporaryDirectory(prefix='independent-terminal-') as folder:
            endpoint = f'http://127.0.0.1:{server.server_port}/v1'
            journal = Path(folder) / 'session.log'
            def command(mode, path=journal):
                return [str(binary), mode, str(path), endpoint, 'terminal-fixture']
            result = run_piped(command('create'))
            assert result.returncode and b'requires a terminal' in result.stderr and not journal.exists() and not requests
            first = Session(command('create'))
            sessions.callback(first.close)
            first.expect('Ready')
            marker = first.send('unicode 界\r'.encode())
            first.expect('[Turn complete]', marker)
            assert first.process.poll() is None and len(requests) == 2
            assert b'\\u{1b}[31m\\u{202e}' in first.output
            assert b'\x1b[31m' not in first.output and '\u202e'.encode() not in first.output
            first.expect('\x1b[0;1mMARKDOWN_FIXTURE\x1b[0m', marker)
            first.expect('Math x² and α.', marker)
            first.expect('┌──────┬───────┐', marker)
            first.expect('\x1b[0;35mlet', marker)
            first.expect('\x1b[0;90m// kept', marker)
            display_saved = journal.read_bytes()
            marker = first.send(b'/display plain\r')
            first.expect('Display: plain', marker)
            first.expect('**MARKDOWN_FIXTURE**', marker)
            first.expect(MATH_TEXT, marker)
            first.expect('| Name | Score |', marker)
            first.expect('let answer = 42; // kept', marker)
            marker = first.send(b'/display markdown\r')
            first.expect('Display: markdown', marker)
            first.expect('\x1b[0;1mMARKDOWN_FIXTURE\x1b[0m', marker)
            first.expect('Math x² and α.', marker)
            first.expect('┌──────┬───────┐', marker)
            first.expect('\x1b[0;35mlet', marker)
            assert journal.read_bytes() == display_saved and len(requests) == 2
            first.send(b'/name Saved fixture\r')
            first.expect('Session name saved')
            marker = first.send(b'blocked\r')
            assert blocked.wait(10)
            first.expect('BLOCKED_FIXTURE', marker)
            display_saved = journal.read_bytes()
            marker = first.send(b'/display plain\r')
            first.expect('Display: plain', marker)
            marker = first.send(b'/display markdown\r')
            first.expect('Display: markdown', marker)
            assert journal.read_bytes() == display_saved and len(requests) == 3
            first.send(b'unsent follow-up\x1b\r')
            first.expect('Queued follow-up')
            first.send(b'/name Queued fixture\r')
            first.expect('Session name queued')
            marker = first.send(b'\x1b')
            first.expect('Inference cancelled', marker)
            first.expect('Session name saved', marker)
            marker = first.send(b'/queue\r')
            first.expect('Follow-up: ["unsent follow-up"]', marker)
            assert len(requests) == 3 and first.process.poll() is None
            first.send(b'/discard\r')
            first.expect('Unsent queue cleared')
            first.send(b'/quit\r')
            first.finish()
            before = journal.read_bytes()
            old = frames(journal)
            events = [row['event'] for _, row in old if row['kind'] == 'event']
            assert [row['text'] for row in events if row['type'] == 'user'] == ['unicode 界', 'blocked']
            assert sum(row['type'] == 'tool_started' for row in events) == 1
            failed = [row for row in events if row['type'] == 'reply_failed']
            assert len(failed) == 1 and failed[0]['purpose'] == 'assistant'
            assert failed[0]['failure']['kind'] == 'cancelled'
            assert 'BLOCKED_FIXTURE' in failed[0]['failure']['partial']['text']
            assert [row['name'] for _, row in old if row['kind'] == 'name'][-1] == 'Queued fixture'
            second = Session(command('open'), no_color=True)
            sessions.callback(second.close)
            second.expect('Queued fixture')
            second.expect('Failed assistant reply')
            second.expect('BLOCKED_FIXTURE')
            assert len(requests) == 3 and journal.read_bytes() == before
            assert b'**MARKDOWN_FIXTURE**' not in second.output
            second.expect('MARKDOWN_FIXTURE')
            second.expect('Math x² and α.')
            assert not re.search(rb'\x1b\[[0-9;]*m', second.output)
            marker = second.send(b'resumed\r')
            second.expect('[Turn complete]', marker)
            assert len(requests) == 5 and journal.read_bytes().startswith(before)
            rows = frames(journal)
            completed = [(ident, row) for ident, row in rows if row['kind'] == 'event' and row['event']['type'] == 'assistant' and not row['event']['message']['calls']]
            assert len(completed) == 2
            assert all(MATH_TEXT in row['event']['message']['text'] for _, row in completed)
            assert all(TABLE_TEXT in row['event']['message']['text'] for _, row in completed)
            marker = second.send(('/tree ' + completed[0][0] + '\r').encode())
            second.expect('You: unicode', marker)
            marker = second.send(b'/continue\r')
            second.expect('turn is complete', marker)
            assert len(requests) == 5
            second.send(b'/quit\r')
            second.finish()
            failed = Session(command('create'))
            sessions.callback(failed.close)
            failed.finish(success=False)
            assert len(requests) == 5
            signalled = Session(command('open'))
            sessions.callback(signalled.close)
            signalled.expect('Ready')
            signalled.process.send_signal(signal.SIGTERM)
            signalled.finish()
            assert len(requests) == 5
            unsaved = Session(command('open'))
            sessions.callback(unsaved.close)
            unsaved.expect('Ready')
            original = journal.read_bytes()
            journal.chmod(0o644)
            marker = unsaved.send(b'/name Unsaved idle name\r')
            unsaved.expect('Error:', marker)
            marker = unsaved.send(b'/queue\r')
            unsaved.expect('Pending names: ["Unsaved idle name"]', marker)
            unsaved.send(b'/quit\r')
            unsaved.finish(success=False)
            assert journal.read_bytes() == original and len(requests) == 5
            journal.chmod(0o600)
            return dict(passed=True, real_provider_credentials_used=False, synthetic_credential_fixture_used=True,
                        model_or_visual_accuracy_measured=False, requests=5, pty_sessions=5,
                        pipes_create_no_state=True, model_text_never_becomes_commands=True,
                        control_output_escaped=True, cancelled_followup_stays_unsent=True,
                        queued_name_persists_after_worker=True, restart_preserves_bytes_and_history=True,
                        completed_branch_resume_no_request=True, constructor_failure_restores_terminal=True,
                        signal_exit_restores_terminal=True, idle_unsaved_name_causes_failed_exit=True,
                        markdown_and_plain_views_preserve_journal=True, busy_display_change_does_not_cancel=True,
                        mathematical_views_preserve_journal=True,
                        table_views_preserve_journal=True, syntax_views_preserve_journal=True,
                        no_color_keeps_formatted_text_without_sgr=True,
                        all_terminal_flags_restored=True)
    finally:
        release.set()
        sessions.close()


if __name__ == '__main__':
    print(json.dumps(check(Path(sys.argv[1]).resolve(strict=True))))
