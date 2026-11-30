"""Bounded private PTYs; verify restored modes before exit-hook output."""
import json
import fcntl
import os
import pty
import re
import select
import signal
import subprocess
import sys
import termios
import time

cases = []
plans = ('normal', 'finish-error', 'output-error', 'both-errors',
             'initialize-error', 'update-error', 'signal-after', 'stalled-output',
             'nonblocking', 'mouse-normal', 'mouse-button', 'mouse-update-error',
             'mouse-finish-error', 'mouse-output-error', 'mouse-suspend', 'mouse-toggle',
             'resume-repeat', 'mouse-resume-repeat', 'resume-error-retry', 'mouse-resume-error-retry')
selected = set(sys.argv[2:])
assert selected <= set(plans), selected
for mode in plans:
    if selected and mode not in selected:
        continue
    master, slave = pty.openpty()
    original = termios.tcgetattr(slave)
    flags = fcntl.fcntl(slave, fcntl.F_GETFL)
    if mode=='nonblocking':
        flags |= os.O_NONBLOCK
        fcntl.fcntl(slave, fcntl.F_SETFL, flags)
    process = subprocess.Popen([sys.argv[1]], stdin=slave, stdout=slave, stderr=slave,
        env={'PATH':'/usr/bin:/bin','LC_ALL':'C.UTF-8','LOCAL_AGENT_TTY_CONTRACT_MODE':mode})
    data = bytearray()
    killed = False
    ready = None
    mouse_enter_sent = False
    deadline = time.monotonic()+9
    try:
        while process.poll() is None:
            assert time.monotonic()<deadline, (mode, 'stalled', bytes(data[-4000:]))
            paused = ready is not None and ((mode=='signal-after' and not killed) or
                       (mode=='stalled-output' and time.monotonic()-ready<6))
            if select.select([] if paused else [master], [], [], .02)[0]:
                data.extend(os.read(master, 65536))
                assert len(data)<1024*1024
            ready_marker = b'RESUME_READY' if 'resume-' in mode else b'MOUSE_READY'
            if (mode == 'mouse-suspend' or 'resume-' in mode) and ready_marker in data and not mouse_enter_sent:
                os.write(master,b'\r');mouse_enter_sent=True
            if ready is None and b'AFTER_RESTORE_OK' in data:
                ready = time.monotonic()
            if mode=='signal-after' and ready is not None and time.monotonic()-ready>.15 and not killed:
                process.send_signal(signal.SIGTERM);killed=True
        process.wait(timeout=1)
        while select.select([master], [], [], 0)[0]:
            data.extend(os.read(master, 65536))
        assert termios.tcgetattr(slave)==original, mode
        assert fcntl.fcntl(slave, fcntl.F_GETFL)==flags, mode
        assert b'\x1b[?1049h' in data and b'\x1b[?1049l' in data, mode
        hooked = mode not in ('initialize-error', 'update-error', 'mouse-update-error')
        assert (b'AFTER_RESTORE_OK' in data)==hooked, (mode, bytes(data))
        if hooked:
            assert data.index(b'\x1b[?1049l')<data.index(b'AFTER_RESTORE_OK'), mode
        expected = 0 if mode in ('normal', 'nonblocking', 'mouse-normal', 'mouse-button', 'mouse-suspend', 'mouse-toggle') or 'resume-' in mode else 1
        assert process.returncode==expected, (mode, process.returncode, bytes(data))
        error = {'finish-error':b'FINISH_FAILURE','both-errors':b'FINISH_FAILURE',
                 'output-error':b'OUTPUT_FAILURE','initialize-error':b'INIT_FAILURE',
                 'update-error':b'UPDATE_FAILURE', 'mouse-update-error':b'UPDATE_FAILURE',
                 'mouse-finish-error':b'FINISH_FAILURE', 'mouse-output-error':b'OUTPUT_FAILURE',
                 'signal-after':b'Exit output cancelled by terminal signal',
                 'stalled-output':b'Exit output exceeded five seconds'}.get(mode)
        if error:assert error in data, (mode, bytes(data))
        if mode=='both-errors':assert b'OUTPUT_FAILURE' not in data
        # Model the parent's pre-existing keyboard flags from actual emitted
        # Kitty push/pop bytes. Termios alone cannot detect a leaked stack.
        keyboard_flags = 21
        keyboard_stack = []
        keyboard_pushes = keyboard_pops = 0
        for match in re.finditer(rb'\x1b\[(>1u|<u)', data):
            if match[1] == b'>1u':
                keyboard_stack.append(keyboard_flags)
                keyboard_flags = 1
                keyboard_pushes += 1
            else:
                assert keyboard_stack, (mode, 'Keyboard pop without push')
                keyboard_flags = keyboard_stack.pop()
                keyboard_pops += 1
        assert not keyboard_stack and keyboard_flags == 21, (mode, 'Parent keyboard state changed', keyboard_pushes, keyboard_pops)
        if mode.endswith('resume-repeat'):
            assert keyboard_pushes == keyboard_pops == 2, (mode, keyboard_pushes, keyboard_pops)
        if mode.endswith('resume-error-retry'):
            assert keyboard_pushes == keyboard_pops >= 2 and b'FAILED_RESUME_ROLLED_BACK' in data, mode
        mouse_modes=(9,1000,1001,1002,1003,1004,1005,1006,1015,1016)
        initial_modes={value:value in (1002,1004,1016) for value in mouse_modes}
        current_modes=dict(initial_modes);saved_modes={};saves=restores=0
        for match in re.finditer(rb'\x1b\[\?([0-9;]+)([hlrs])',data):
            numbers=[int(value) for value in match[1].split(b';')]
            relevant=[value for value in numbers if value in mouse_modes]
            for value in relevant:
                if match[2]==b's':saved_modes[value]=current_modes[value]
                elif match[2]==b'r':current_modes[value]=saved_modes[value]
                else:current_modes[value]=match[2]==b'h'
            if relevant and match[2]==b's':saves+=1
            if relevant and match[2]==b'r':restores+=1
        if mode.startswith('mouse-'):
            expected_periods=2 if mode=='mouse-suspend' or 'resume-' in mode else 1
            if mode.endswith('resume-error-retry'):
                assert saves==restores and saves>=expected_periods,(mode,saves,restores,bytes(data))
            else:assert saves==restores==expected_periods,(mode,saves,restores,bytes(data))
            assert current_modes==initial_modes,(mode,current_modes)
            if mode=='mouse-suspend':assert b'MOUSE_SUSPENDED' in data
            if mode=='mouse-button':assert b'\x1b[?1003h' not in data
            else:assert b'\x1b[?1003h' in data
        else:assert saves==restores==0,'Legacy default enabled mouse tracking'
        cases.append({'mode':mode,'terminal_restored':True,'stdout_flags_restored':True,
                      'hooked':hooked,'exit_code':process.returncode,'mouse_protocol_periods':saves,
                      'keyboard_protocol_periods':keyboard_pushes,'modeled_parent_keyboard_flags_restored':keyboard_flags==21,
                      'modeled_parent_mouse_modes_restored':current_modes==initial_modes})
    finally:
        if process.poll() is None:
            process.kill();process.wait(timeout=2)
        os.close(master);os.close(slave)
assert cases and (not selected or {case['mode'] for case in cases} == selected)
print(json.dumps({'passed':True,'cases':cases,'model_requests':0,'mouse_mode_scope':'Actual PTY control bytes and modeled XTerm mode values; not physical emulator acceptance'}))
