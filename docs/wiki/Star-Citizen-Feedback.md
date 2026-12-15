# Star Citizen feedback

Switches can show what the game says instead of guessing. The GEAR toggle lights when the gear
is down and blinks while it moves; lamps and gauges show fuel, shields, IFCS modes and
countermeasures. The panel header shows `SC LIVE` when data flows.

## How it works

Star Citizen can run a local telemetry service (`sc.game.telemetry.v1.GameTelemetryService`,
gRPC on 127.0.0.1). CIG has not documented it and it may change or vanish with any patch;
see the Spectrum threads
[external cockpit](https://robertsspaceindustries.com/spectrum/community/SC/forum/50259/thread/developer-clarification-please-external-cockpit-in)
and [telemetry open to the community](https://robertsspaceindustries.com/spectrum/community/SC/forum/50259/thread/any-chance-telemetry-could-stay-open-to-the-commun).
Phosphor only **reads** it. Buttons still go through the virtual joystick.

Phosphor reads the message layout from the newest `Bin64/StarCitizen.exe` it can find
(Windows drives, `~/Games/star-citizen`, Lutris and Wine prefixes) and caches it in the config
folder, so it keeps working across patches as long as the service exists.

## Turning it on in the game

- **LIVE 4.10**: set the environment variable `GRPC_CLIENT_SERVER_ENABLED=true` before the RSI
  Launcher starts. Windows: add it as a user environment variable, restart the launcher.
  Linux: add it to the Wine launch script or the Lutris game's environment variables.
- **PTU 5.0**: add `server.game.telemetry.enabled=1` to `USER.cfg`.
- Default port 2942; `GRPC_CLIENT_SERVER_PORT` changes it. Phosphor tries 2942 and 50051.

The LINK page shows: GAME NOT FOUND, GAME NOT REPORTING, CONNECTED, WAITING (menus), or LIVE.

## Settings

| Variable | Effect |
|---|---|
| `VFD_TELEMETRY=off` | Never look for the game |
| `VFD_TELEMETRY=mock` | Fake ship data, to try lamps without the game |
| `VFD_TELEMETRY_PORT=n` | Try this port first |
| `SC_EXE=path` | Use this `StarCitizen.exe` for the schema |

fish: `env VFD_TELEMETRY=mock phosphor-vfd`

## In modules

```json
{"id": "gear", "kind": "toggle", "output": {"out": "joy_button", "button": 4},
 "feedback": {"signal": "gear", "on": ["deployed"], "busy": ["deploying", "retracting"]}}
{"id": "fuel", "kind": "gauge", "output": {"out": "none"},
 "feedback": {"signal": "fuel", "max": 1, "unit": "%"}}
```

| Field | Meaning |
|---|---|
| `signal` | Signal name (below) or a full dotted schema path |
| `on` | Values that count as on. Empty: true, non-zero, or any text but off/none/retracted |
| `busy` | Values that blink the lamp |
| `warn` | Values that turn it amber |
| `max`, `unit` | Gauges: value of a full bar, unit text (`%` shows percent) |

A toggle with feedback taps once per flip. If the game does not follow within 1.5 s it falls
back to what the game shows. Without the game it works like a normal switch.

## Signal names

`gear`, `vtol`, `landed`, `lights`, `mode`, `mode.spooled`, `hull`, `shield`, `shield.0`–`7`,
`speed`, `fuel`, `qfuel`, `heading`, `vspeed`, `g`, `altitude`, `radar`, `boost`,
`boost.output`, `boost.reserve`, `boost.critical`, `power.<system>`,
`ifcs.coupled|esp|gsafe|cruise|limiter|proximity|gravity|stability`,
`ann.pwr|wpn|thr|shld|cool|qdrv|radr|prox|hit|misl`, `decoy`, `noise`, `health`, `oxygen`,
`seat`, `in_ship`, `seated`, `ship`.

The editor's SIGNAL field suggests these plus everything the game is sending right now.
