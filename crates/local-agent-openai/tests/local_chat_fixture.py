"""Scripted loopback requests through the built example; no visual/model accuracy."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

FAKE_CREDENTIAL = 'synthetic-provider-fixture-only-credential'


def check(binary):
    requests = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_POST(self):
            assert self.path == '/v1/chat/completions'
            assert self.headers.get('Authorization') == 'Bearer ' + FAKE_CREDENTIAL
            length = int(self.headers['Content-Length'])
            assert 0 < length < 262144
            body = json.loads(self.rfile.read(length))
            assert body['model'] == 'independent-example-fixture'
            assert body['stream'] is True and body['max_tokens'] == 256
            assert len(body['tools']) == 1 and body['tools'][0]['function']['name'] == 'echo'
            requests.append(body)
            latest = body['messages'][-1]
            if latest['role'] == 'tool':
                result = json.loads(latest['content'])
                assert result['is_error'] is False
                delta = {'content': result['result']['echo']}
                finish = 'stop'
            else:
                assert latest['role'] == 'user'
                delta = {'tool_calls': [{'index': 0, 'id': 'echo-1', 'type': 'function',
                                        'function': {'name': 'echo', 'arguments': json.dumps({'text': latest['content']})}}]}
                finish = 'tool_calls'
            value = {'choices': [{'index': 0, 'delta': delta, 'finish_reason': finish}]}
            data = ('data: ' + json.dumps(value) + '\n\ndata: [DONE]\n\n').encode()
            self.send_response(200)
            self.send_header('Content-Type', 'text/event-stream')
            self.send_header('Content-Length', str(len(data)))
            self.send_header('Connection', 'close')
            self.end_headers()
            self.wfile.write(data)

    with ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
        server.daemon_threads = True
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        endpoint = 'http://127.0.0.1:' + str(server.server_port) + '/v1'
        with tempfile.TemporaryDirectory(prefix='independent-provider-example-') as folder:
            path = Path(folder) / 'session.log'
            environment = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C.UTF-8', 'LOCAL_AGENT_API_KEY': FAKE_CREDENTIAL}

            def run(mode, text=None, success=True):
                command = [str(binary), mode, str(path), endpoint, 'independent-example-fixture']
                if text is not None:
                    command.append(text)
                result = subprocess.run(command, env=environment, capture_output=True, text=True, timeout=30)
                assert FAKE_CREDENTIAL not in result.stdout + result.stderr
                assert (result.returncode == 0) == success, result.stderr
                return json.loads(result.stdout) if success else result.stderr

            created = run('create', 'hello 界')
            before = path.read_bytes()
            inspected = run('inspect')
            assert len(requests) == 2 and path.read_bytes() == before
            assert created['text'] == 'hello 界' and created['requests'] == 2 and created['executions'] == 1
            assert created['entries'] == inspected['entries'] == 5
            assert inspected['requests'] == inspected['executions'] == inspected['pending'] == 0
            assert 'turn is complete' in run('resume', success=False)
            assert path.read_bytes() == before and len(requests) == 2
            run('create', 'never overwrite', success=False)
            assert path.read_bytes() == before and len(requests) == 2
            continued = run('message', 'next request é🦀')
            after = path.read_bytes()
            inspected_again = run('inspect')
            assert after.startswith(before) and path.read_bytes() == after
            assert continued['text'] == 'next request é🦀' and continued['requests'] == 2 and continued['executions'] == 1
            assert continued['entries'] == inspected_again['entries'] == 10
            assert inspected_again['requests'] == inspected_again['executions'] == inspected_again['pending'] == 0
            assert len(requests) == 4
            assert len({v['session'] for v in [created, inspected, continued, inspected_again]}) == 1
            value = {'passed': True, 'requests': 4, 'created': created, 'inspected': inspected,
                     'continued': continued, 'inspected_again': inspected_again,
                     'original_bytes_preserved': True, 'completed_resume_no_requests': True,
                     'create_existing_no_overwrite_or_requests': True,
                     'real_provider_credentials_used': False, 'synthetic_credential_fixture_used': True,
                     'visual_or_model_accuracy_measured': False}
        server.shutdown()
        thread.join()
    return value


if __name__ == '__main__':
    print(json.dumps(check(Path(sys.argv[1]).resolve(strict=True)), ensure_ascii=False))
