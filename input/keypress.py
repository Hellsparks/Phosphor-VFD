"""
Input sidecar — persistent process that fires synthetic keystrokes.

Protocol: one JSON object per line on stdin → one JSON response per line on stdout.

Request shapes
--------------
  {"op": "tap",   "keys": ["n"]}               # press + release
  {"op": "down",  "keys": ["shift"]}            # key-down (hold button start)
  {"op": "up",    "keys": ["shift"]}            # key-up  (hold button end)
  {"op": "combo", "keys": ["lalt", "l"]}        # press all together, release reversed

Key name convention (case-insensitive)
---------------------------------------
  a–z, 0–9, f1–f12
  shift / lshift / rshift
  ctrl  / lctrl  / rctrl
  alt   / lalt   / ralt
  tab, space, enter, esc, backspace, delete
  home, end, up, down, left, right, pageup, pagedown
  insert, capslock
"""

import sys
import json
import platform
import time

OS = platform.system()  # 'Windows' or 'Linux'

# ---------------------------------------------------------------------------
# Linux backend — python-evdev via /dev/uinput
# ---------------------------------------------------------------------------

if OS == 'Linux':
    from evdev import UInput, ecodes  # type: ignore

    _KEYMAP: dict[str, int] = {
        **{chr(c): getattr(ecodes, f'KEY_{chr(c).upper()}') for c in range(ord('a'), ord('z') + 1)},
        **{str(n): getattr(ecodes, f'KEY_{n}') for n in range(10)},
        **{f'f{i}': getattr(ecodes, f'KEY_F{i}') for i in range(1, 13)},
        'shift':      ecodes.KEY_LEFTSHIFT,
        'lshift':     ecodes.KEY_LEFTSHIFT,
        'rshift':     ecodes.KEY_RIGHTSHIFT,
        'ctrl':       ecodes.KEY_LEFTCTRL,
        'lctrl':      ecodes.KEY_LEFTCTRL,
        'rctrl':      ecodes.KEY_RIGHTCTRL,
        'alt':        ecodes.KEY_LEFTALT,
        'lalt':       ecodes.KEY_LEFTALT,
        'ralt':       ecodes.KEY_RIGHTALT,
        'tab':        ecodes.KEY_TAB,
        'space':      ecodes.KEY_SPACE,
        'enter':      ecodes.KEY_ENTER,
        'esc':        ecodes.KEY_ESC,
        'backspace':  ecodes.KEY_BACKSPACE,
        'delete':     ecodes.KEY_DELETE,
        'home':       ecodes.KEY_HOME,
        'end':        ecodes.KEY_END,
        'up':         ecodes.KEY_UP,
        'down':       ecodes.KEY_DOWN,
        'left':       ecodes.KEY_LEFT,
        'right':      ecodes.KEY_RIGHT,
        'pageup':     ecodes.KEY_PAGEUP,
        'pagedown':   ecodes.KEY_PAGEDOWN,
        'insert':     ecodes.KEY_INSERT,
        'capslock':   ecodes.KEY_CAPSLOCK,
    }

    _CAPS = {ecodes.EV_KEY: [c for c in ecodes.KEY.keys() if 0 <= c <= 767]}
    _ui: UInput = UInput(_CAPS, name='phosphor-vfd')

    # press hold time in seconds — long enough for games to register
    _HOLD_S = 0.030

    def _code(key: str) -> int:
        k = key.lower()
        if k not in _KEYMAP:
            raise ValueError(f'unknown key: {key!r}')
        return _KEYMAP[k]

    def _tap(keys: list[str]) -> dict:
        codes = [_code(k) for k in keys]
        for c in codes:
            _ui.write(ecodes.EV_KEY, c, 1)
        _ui.syn()
        time.sleep(_HOLD_S)
        for c in reversed(codes):
            _ui.write(ecodes.EV_KEY, c, 0)
        _ui.syn()
        return {'ok': True}

    def _down(keys: list[str]) -> dict:
        codes = [_code(k) for k in keys]
        for c in codes:
            _ui.write(ecodes.EV_KEY, c, 1)
        _ui.syn()
        return {'ok': True}

    def _up(keys: list[str]) -> dict:
        codes = [_code(k) for k in keys]
        for c in reversed(codes):
            _ui.write(ecodes.EV_KEY, c, 0)
        _ui.syn()
        return {'ok': True}

    def _combo(keys: list[str]) -> dict:
        return _tap(keys)

# ---------------------------------------------------------------------------
# Windows backend — pynput
# ---------------------------------------------------------------------------

elif OS == 'Windows':
    from pynput import keyboard as _kb  # type: ignore

    _ctrl = _kb.Controller()

    _SPECIAL: dict[str, '_kb.Key'] = {
        'shift':      _kb.Key.shift,
        'lshift':     _kb.Key.shift_l,
        'rshift':     _kb.Key.shift_r,
        'ctrl':       _kb.Key.ctrl,
        'lctrl':      _kb.Key.ctrl_l,
        'rctrl':      _kb.Key.ctrl_r,
        'alt':        _kb.Key.alt,
        'lalt':       _kb.Key.alt_l,
        'ralt':       _kb.Key.alt_r,
        'tab':        _kb.Key.tab,
        'space':      _kb.Key.space,
        'enter':      _kb.Key.enter,
        'esc':        _kb.Key.esc,
        'backspace':  _kb.Key.backspace,
        'delete':     _kb.Key.delete,
        'home':       _kb.Key.home,
        'end':        _kb.Key.end,
        'up':         _kb.Key.up,
        'down':       _kb.Key.down,
        'left':       _kb.Key.left,
        'right':      _kb.Key.right,
        'pageup':     _kb.Key.page_up,
        'pagedown':   _kb.Key.page_down,
        'insert':     _kb.Key.insert,
        'capslock':   _kb.Key.caps_lock,
        **{f'f{i}': getattr(_kb.Key, f'f{i}') for i in range(1, 13)},
    }

    def _resolve(key: str):
        k = key.lower()
        if k in _SPECIAL:
            return _SPECIAL[k]
        if len(k) == 1:
            return _kb.KeyCode.from_char(k)
        raise ValueError(f'unknown key: {key!r}')

    def _tap(keys: list[str]) -> dict:
        resolved = [_resolve(k) for k in keys]
        for r in resolved:
            _ctrl.press(r)
        for r in reversed(resolved):
            _ctrl.release(r)
        return {'ok': True}

    def _down(keys: list[str]) -> dict:
        for k in keys:
            _ctrl.press(_resolve(k))
        return {'ok': True}

    def _up(keys: list[str]) -> dict:
        for k in reversed(keys):
            _ctrl.release(_resolve(k))
        return {'ok': True}

    def _combo(keys: list[str]) -> dict:
        return _tap(keys)

else:
    def _tap(keys):  # type: ignore[misc]
        raise RuntimeError(f'unsupported OS: {OS}')
    _down = _up = _combo = _tap  # type: ignore[assignment]


# ---------------------------------------------------------------------------
# Dispatch
# ---------------------------------------------------------------------------

def _handle(cmd: dict) -> dict:
    op = cmd.get('op')
    keys = cmd.get('keys') or []
    if not isinstance(keys, list) or not all(isinstance(k, str) for k in keys):
        return {'ok': False, 'error': 'keys must be a list of strings'}
    if op == 'tap':
        return _tap(keys)
    if op == 'down':
        return _down(keys)
    if op == 'up':
        return _up(keys)
    if op == 'combo':
        return _combo(keys)
    return {'ok': False, 'error': f'unknown op: {op!r}'}


def main() -> None:
    for raw in sys.stdin:
        raw = raw.strip()
        if not raw:
            continue
        try:
            cmd = json.loads(raw)
            result = _handle(cmd)
        except Exception as exc:
            result = {'ok': False, 'error': str(exc)}
        sys.stdout.write(json.dumps(result) + '\n')
        sys.stdout.flush()


if __name__ == '__main__':
    main()
