"""Bounded actual-PTY input fixture, without provider or application data."""
import os
import pty
import re
import select
import subprocess
import sys
import termios
import time


def check(binary, mode):
    master, slave = pty.openpty()
    before = termios.tcgetattr(slave)
    process = None
    output = bytearray()
    last_count = 0
    deadline = time.monotonic() + 30

    def pump():
        assert time.monotonic() < deadline, 'PTY fixture timed out'
        if select.select([master], [], [], 0.05)[0]:
            output.extend(os.read(master, 65536))
        assert len(output) <= 2 * 1024 * 1024, 'PTY output bound exceeded'

    def frame(after=0, minimum_count=0):
        nonlocal last_count
        stop = time.monotonic() + 5
        while True:
            frames = list(re.finditer(r'INPUT_FRAME (\d+)\n(.*?)\nEND_FRAME',
                                      output[after:].decode().replace('\r', ''), re.S))
            if frames and int(frames[-1][1]) >= minimum_count:
                last_count = int(frames[-1][1])
                return frames[-1][2]
            assert process.poll() is None, output[-8000:].decode(errors='replace')
            assert time.monotonic() < stop, output[-8000:].decode(errors='replace')
            pump()

    def send(data):
        after = len(output)
        assert os.write(master, data) == len(data)
        return frame(after, minimum_count=last_count + 1)

    try:
        process = subprocess.Popen(
            [binary, '--ignored', '--exact', 'tty_fixture_child', '--nocapture'],
            stdin=slave, stdout=slave, stderr=slave,
            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C.UTF-8',
                 'TERMINAL_INPUT_FIXTURE_MODE': mode})
        frame()
        if mode.startswith('escape-error'):
            # The same callback error must be recoverable for a complete
            # enhanced packet and a lone Escape resolved by the idle deadline.
            text = send(b'\x1b[27u')
            assert text.count('error:fixture escape error') == 1, text
            text = send(b'\x1b')
            assert text.count('error:fixture escape error') == 2, text
            assert ('sequence: [27], key: Some(Escape)' in text if mode.endswith('events')
                    else text.count('semantic:Escape') == 2), text
            count = last_count
            text = send(b'\x01\x1bOPafter-error')
            assert last_count == count + (3 if mode.endswith('events') else 2), text
            assert 'Text("after-error")' in text, text
            if mode.endswith('events'):
                assert 'sequence: [27, 79, 80], key: None' in text, text
            after = len(output)
            os.write(master, b'\x04\x01')
            while process.poll() is None:
                pump()
            while select.select([master], [], [], 0)[0]:
                pump()
            assert process.returncode == 0, output[-8000:]
            final = re.search(r'FINISH_EVENT_COUNT (\d+)\n([^\n]*)\n',
                              output[after:].decode().replace('\r', ''))
            assert final and int(final[1]) == last_count + 1, output[-8000:]
            assert final[2].endswith('Some(Eof) }' if mode.endswith('events') else 'semantic:Eof'), final[2]
            assert termios.tcgetattr(slave) == before, 'Terminal mode was not restored'
            assert b'\x1b[<u\x1b[?2004l\x1b[?25h\x1b[0m\x1b[?1049l' in output
            print('PTY input passed:', mode)
            return
        if mode.startswith('appearance'):
            assert b'\x1b[?2031h' in output and b'\x1b[?996n' in output and b'\x1b]11;?\x07' in output
            text = send(b'\x1b]11;rgb:ffff/ffff/ffff\x1b\\\x1b[?997;1nword')
            assert 'scheme:Dark' in text and 'scheme:Light' not in text and 'Text("word")' in text
            assert '997' not in text and 'ffff' not in text
            text = send(b'\x1b[?997;2n')
            assert text.count('scheme:Light') == 1 and '997' not in text
            text = send(b'\x1b[200~\x1b]11;#000000\x07\x1b[?997;1n\x1b[201~')
            assert 'Paste(' in text and text.count('scheme:Dark') == 1
            after = len(output)
            os.write(master, b'\x04')
            while process.poll() is None:
                pump()
            while select.select([master], [], [], 0)[0]:
                pump()
            assert process.returncode == 0, output[-8000:]
            assert termios.tcgetattr(slave) == before
            assert b'\x1b[?2031l' in output[after:] and b'\x1b[?1049l' in output[after:]
            print('PTY input passed:', mode)
            return
        text = send(b'\x01\x1b[H\x12\x1bOP')
        if mode == 'events':
            for expected in ('sequence: [1]', 'sequence: [27, 91, 72]',
                             'sequence: [18], key: None', 'sequence: [27, 79, 80], key: None'):
                assert expected in text, text
            assert text.count('Some(Home)') == 2, text
        else:
            assert text.count('semantic:Home') == 2 and 'event:' not in text, text

        text = send(b'\x1b[[A\x1b[[B\x1b[[C\x1b[[D\x1b[[Econsole-marker')
        if mode == 'events':
            for last in range(65, 70):
                assert f'sequence: [27, 91, 91, {last}], key: None' in text, text
        assert 'Text("console-marker")' in text and 'Text("ABCDEconsole-marker")' not in text, text
        text = send(b'\x1b[[5~\x1b[[6~')
        assert ('Some(PageUp)' in text and 'Some(PageDown)' in text if mode == 'events'
                else 'semantic:PageUp' in text and 'semantic:PageDown' in text), text

        text = send(b'\x1b[200~/quit\r\n\x03\x01\x1bOP\x1b[201~')
        assert r'Paste("/quit\n\u{3}\u{1}\u{1b}OP")' in text, text
        text = send(b'\x1b')
        assert ('sequence: [27], key: Some(Escape)' if mode == 'events'
                else 'semantic:Escape') in text, text
        # A discard requested by the expired Escape must be consumed there,
        # rather than unexpectedly skipping the second event in the next read.
        text = send(b'\x01\x1bOP')
        if mode == 'events':
            assert text.count('sequence: [27, 79, 80], key: None') == 2, text

        text = send(b'\x1b[97;5u\x1b[97;5:2u\x1b[97;5:3u')
        assert ('sequence: [27, 91, 57, 55, 59, 53, 117]' in text
                if mode == 'events' else text.count('semantic:Home') == 5), text
        assert '53, 58, 51, 117]' not in text, text  # release omitted
        text = send(b'\x05\x01')
        assert 'error:fixture error' in text, text

        before_discard = text.count('key: None')
        text = send(b'discard\x12\x1bOP')
        assert text.count('key: None') == before_discard, text
        # Discard is per read; the following read must still work.
        text = send(b'after')
        assert 'Text("after")' in text, text
        after = len(output)
        assert os.write(master, b'\x04\x01\x12\x1bOP') == 6
        while process.poll() is None:
            pump()
        while select.select([master], [], [], 0)[0]:
            pump()
        assert process.returncode == 0, output[-8000:].decode(errors='replace')
        final = re.search(r'FINISH_EVENT_COUNT (\d+)\n([^\n]*)\n',
                          output[after:].decode().replace('\r', ''))
        assert final and int(final[1]) == last_count + 1, output[-8000:]
        assert final[2] == ('event:Key { sequence: [4], key: Some(Eof) }'
                            if mode == 'events' else 'semantic:Eof'), final[2]
        assert termios.tcgetattr(slave) == before, 'Terminal mode was not restored'
        assert b'\x1b[<u\x1b[?2004l\x1b[?25h\x1b[0m\x1b[?1049l' in output
        assert b'key: None' not in output[after:], 'Quitting dispatched trailing packets'
        print('PTY input passed:', mode)
    finally:
        if process is not None and process.poll() is None:
            process.kill()
            process.wait(timeout=5)
        os.close(master)
        os.close(slave)


if __name__ == '__main__':
    check(sys.argv[1], sys.argv[2])
