# Controls and outputs

## Kinds

| Kind | Does | Output |
|---|---|---|
| `button` | Press and release with your finger | digital |
| `hold` | Same, styled amber for "keep holding" actions | digital |
| `toggle` | Latching on/off with a lamp | digital |
| `rocker` | Toggle drawn as an OFF/ON strip | digital |
| `slider` | Vertical axis, 0–100 % | axis |
| `knob` | Rotary axis, drag up/down | axis |
| `dpad` | Four directions, uses `dirs` | per direction |
| `stepper` | Minus/plus pair, `dirs.down` / `dirs.up` | per direction |
| `triangle` | Three-way split such as the power triangle. Drag the point; on release it taps `dirs.up` (reset) once, then each corner (`dirs.left`, `dirs.right`, `dirs.down`) as many times as it takes, up to `steps` (default 4) | per direction |
| `lamp` | Shows a game signal, not pressable | none |
| `gauge` | Bar and readout for a numeric game signal | none |
| `label` | Section header | none |

## Outputs

| `out` | Fields | Example |
|---|---|---|
| `joy_button` | `device` (1), `button` 1–128 | gear on button 4 |
| `axis` | `device`, `axis` (`x y z rx ry rz slider dial`), `invert` | throttle on Z |
| `hat` | `device`, `hat` 1–2, `dir` (`up right down left`) | shield faces |
| `keys` | `keys`, e.g. `["lalt","d"]` | doors |
| `macro` | `steps`: `{keys, hold_ms, delay_ms}` | sequences |
| `none` | | lamps, labels |

The joystick has 56 buttons on Linux and up to 128 with vJoy on Windows; the editor warns
beyond what your host offers.

## Toggle modes

`latch`: `"latch"` holds the button down while the switch is on (for "hold" binds).
`"pulse"` taps once per flip (for "toggle" binds, most Star Citizen actions).
A toggle with a `feedback` signal always taps once per flip and follows the game.
`initial` sets the starting state (0/1, or 0–1 for axes).

## Other fields

- `accent: "warn"` draws a control amber.
- `feedback`: see [[Star Citizen feedback|Star-Citizen-Feedback]].
- `sc`: the Star Citizen actions the control is for, e.g.
  `[{"map": "spaceship_movement", "action": "v_toggle_landing_system"}]` (dpads add `"dir"`).
  The panel ignores it; the [[AI assistant (MCP)|AI-Assistant-MCP]] writes a game control profile from it.
