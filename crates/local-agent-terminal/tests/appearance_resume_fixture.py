"""Bounded private PTY appearance lifecycle; no model or collection data."""
import fcntl
import os
import pty
import select
import subprocess
import sys
import termios
import time

master, slave = pty.openpty()
before, flags = termios.tcgetattr(slave), fcntl.fcntl(slave, fcntl.F_GETFL)
process = None
output = bytearray()
deadline = time.monotonic() + 15

def wait(marker, start=0):
    while marker not in output[start:]:
        assert time.monotonic() < deadline and process.poll() is None, bytes(output[-5000:])
        if select.select([master], [], [], .03)[0]:
            output.extend(os.read(master, 65536))
        assert len(output) < 1024*1024

try:
    process = subprocess.Popen([sys.argv[1], '--ignored', '--exact', 'appearance_resume_child', '--nocapture'],
        stdin=slave, stdout=slave, stderr=slave, env={'PATH':'/usr/bin:/bin','LC_ALL':'C.UTF-8'})
    wait(b'APPEARANCE_RESUME Dark 0')
    assert output.count(b'\x1b[?996n') == 1 and output.count(b'\x1b]11;?\x07') == 1
    at=len(output);os.write(master,b'\x1b[?997;2n');wait(b'APPEARANCE_RESUME Light 0',at)
    at=len(output);os.write(master,b'\x0c');wait(b'APPEARANCE_RESUME Light 1',at)
    phase=bytes(output[at:])
    assert phase.index(b'\x1b[?2031l') < phase.index(b'\x1b[?1049l') < phase.index(b'\x1b[?1049h') < phase.index(b'\x1b[?2031h')
    assert output.count(b'\x1b[?996n') == 2 and output.count(b'\x1b]11;?\x07') == 2
    at=len(output);os.write(master,b'\x1b[?997;1n');wait(b'APPEARANCE_RESUME Dark 1',at)
    at=len(output);os.write(master,b'\x04')
    while process.poll() is None:
        assert time.monotonic() < deadline
        if select.select([master], [], [], .03)[0]:output.extend(os.read(master,65536))
    while select.select([master], [], [], 0)[0]:output.extend(os.read(master,65536))
    assert process.wait(timeout=1) == 0 and termios.tcgetattr(slave) == before
    assert fcntl.fcntl(slave, fcntl.F_GETFL) == flags
    assert b'\x1b[?2031l' in output[at:] and b'\x1b[?1049l' in output[at:]
    print('APPEARANCE_RESUME_PASSED')
finally:
    if process is not None and process.poll() is None:process.kill();process.wait(timeout=2)
    os.close(master);os.close(slave)
