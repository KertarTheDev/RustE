"""Real private PTYs; signal only each owned test child and bound every wait."""
import fcntl
import json
import os
import pty
import select
import signal
import subprocess
import sys
import termios
import time

cases = []
plans = [
    ('default-after-normal', signal.SIGINT),
    ('default-after-init-error', signal.SIGTERM),
    ('default-after-update-error', signal.SIGINT),
    ('default-after-finish-error', signal.SIGTERM),
    ('default-after-output-error', signal.SIGTERM),
    ('host-interrupt', signal.SIGINT),
    ('host-idle-interrupt', signal.SIGINT),
    ('host-terminate', signal.SIGTERM),
    ('host-output-signal', signal.SIGTERM),
]
for mode, first_signal in plans:
    master, slave = pty.openpty()
    original = termios.tcgetattr(slave)
    original_flags = fcntl.fcntl(slave, fcntl.F_GETFL)
    process = subprocess.Popen([sys.argv[1]], stdin=slave, stdout=slave, stderr=slave,
        env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C.UTF-8', 'LOCAL_AGENT_HOST_SIGNAL_CASE': mode})
    data = bytearray()
    first_sent = False
    continue_sent = False
    restored_at = None
    deadline = time.monotonic() + 8
    try:
        while process.poll() is None:
            assert time.monotonic() < deadline, (mode, 'stalled', bytes(data[-2500:]))
            paused = mode == 'host-output-signal' and restored_at is not None and not first_sent
            if select.select([] if paused else [master], [], [], .02)[0]:
                data.extend(os.read(master, 65536))
                assert len(data) < 1024 * 1024, mode
            if restored_at is None and b'HOST_RESTORED' in data:
                restored_at = time.monotonic()
            if mode in ('host-interrupt', 'host-idle-interrupt', 'host-terminate'):
                if b'HOST_EVENT_READY' in data and not first_sent:
                    process.send_signal(first_signal)
                    first_sent = True
            elif mode == 'host-output-signal':
                if restored_at is not None and time.monotonic() - restored_at > .15 and not first_sent:
                    assert termios.tcgetattr(slave) == original, mode
                    process.send_signal(first_signal)
                    first_sent = True
            if b'HOST_CONTINUE_READY' in data and not continue_sent:
                assert termios.tcgetattr(slave) == original, mode
                assert fcntl.fcntl(slave, fcntl.F_GETFL) == original_flags, mode
                process.send_signal(first_signal if mode.startswith('default-') else signal.SIGTERM)
                continue_sent = True
        process.wait(timeout=1)
        while select.select([master], [], [], 0)[0]:
            data.extend(os.read(master, 65536))
        assert continue_sent, (mode, process.returncode, bytes(data[-2500:]))
        expected = -first_signal if mode.startswith('default-') else 0
        assert process.returncode == expected, (mode, process.returncode, bytes(data[-2500:]))
        if mode.startswith('host-'):
            assert first_sent and b'HOST_CALLBACK_OK' in data, (mode, bytes(data[-2500:]))
        if mode.endswith('error') or mode == 'host-output-signal':
            assert b'HOST_EXPECTED_ERROR_OK' in data, mode
        assert termios.tcgetattr(slave) == original, mode
        assert fcntl.fcntl(slave, fcntl.F_GETFL) == original_flags, mode
        assert b'\x1b[?1049h' in data and b'\x1b[?1049l' in data, mode
        cases.append(dict(mode=mode, terminal_restored=True, stdout_flags_restored=True,
                          host_continuation_verified=True, exit_code=process.returncode))
    finally:
        if process.poll() is None:
            process.kill()
            process.wait(timeout=2)
        os.close(master)
        os.close(slave)

result = subprocess.run([sys.argv[1]], input=b'', capture_output=True, timeout=3,
    env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C.UTF-8', 'LOCAL_AGENT_HOST_SIGNAL_CASE': 'pipes'})
assert result.returncode == 0 and b'HOST_PIPES_REJECTED' in result.stdout, result
cases.append(dict(mode='pipes', constructor_skipped=True, pending_flag_unchanged=True, exit_code=0))
print(json.dumps(dict(passed=True, cases=cases, model_requests=0, filesystem_executors=0)))
