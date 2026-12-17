# Phosphor VFD module guide (for the assistant)

A **module** is the panel layout ("view") the phones and tablets show. It is JSON, `format: 2`:
module → pages → controls. Each page has a fixed `canvas` (1120×640 is the standard tablet
landscape size) and each control a pixel `rect` {x,y,w,h} inside it.

## Control kinds

| kind | use for | output |
|---|---|---|
| `button` | momentary press | digital (joy_button, hat, keys, macro) |
| `hold` | press-and-hold actions, drawn amber | digital |
| `toggle` | latching switch with a status lamp | digital; `latch`: `latch` (held while on) or `pulse` (tap per flip) |
| `rocker` | toggle drawn as an OFF/ON strip | digital |
| `slider` | vertical fader | `axis` |
| `knob` | rotary dial | `axis` |
| `dpad` | 4 directions | `dirs` {up,down,left,right} |
| `stepper` | minus/plus pair | `dirs.down` (minus) and `dirs.up` (plus) |
| `triangle` | three-way split (power triangle): drag a point, release to apply | `dirs.left`, `dirs.right`, `dirs.down` (corners) and `dirs.up` (reset); `steps` taps per corner (default 4) |
| `lamp` | indicator driven by a game signal | `{"out":"none"}` + `feedback` |
| `gauge` | bar + readout of a numeric signal | `{"out":"none"}` + `feedback` {signal,max,unit} |
| `xypad` | two-way split on a square (shield faces): drag a marker, release to apply | `output` = reset, `dirs` up/down/left/right; `steps` taps per side (default 4) |
| `label` | section header, 20 px tall | none |
| `custom` | a runtime component from the components folder (`component`, `props`); see `component_guide` file "runtime" | `output` for press/axis, `dirs` for dir messages |
| `deco` | decoration only; `shape`: `frame` (outlined panel, `label` in a header tab), `rule` (hairline), `hatch` (striped plate) | none |

Outputs: `{"out":"joy_button","button":4}`, `{"out":"axis","axis":"z"}` (x y z rx ry rz slider dial),
`{"out":"hat","dir":"up"}`, `{"out":"keys","keys":["lalt","d"]}`, `{"out":"macro","steps":[{"keys":["f1"],"hold_ms":40,"delay_ms":100}]}`, `{"out":"none"}`.
Optional per control: `accent: "warn"` (warn colour, for hostile or dangerous actions), `initial`, `feedback`, `sc`, `steps` (triangle, xypad),
`shape` on button/hold/toggle: `hex`, `chevron_left`, `chevron_right` (arrow-shaped, for prev/next), `tab` (angled corners).

Put `deco` controls first in a page so they sit behind the rest. A `frame` 10 px larger than its
group on each side, with the group's title as its label, replaces the 20 px `label` header
(leave ~40 px at the top for the tab). For shield faces in Star Citizen bind an `xypad`:
up/down/left/right to `v_shield_raise_level_forward/back/left/right` (map `spaceship_defensive`)
and its output to `v_shield_reset_level`.

A `triangle` names its corners WPN/SHD/ENG (from the corner's `sc` action when it mentions
weapons, shields or engine). For the Star Citizen power triangle (map `spaceship_power`) bind
left/right/down to `v_engineering_assignment_weapons_increase`, `…_shields_increase` and
`…_engine_increase`, and up to `v_engineering_assignment_reset`.

## Axis plan (use it in every module)

The virtual joystick has 8 axes, shared by every page and every module. Flight axes (pitch,
yaw, roll, strafes, throttle) belong on the user's own stick or HOTAS, which the game sees as a
separate device, so they are not planned here. Keep each job on its axis in every module, so a
game binding never changes when the panel switches. `auto_assign` follows this plan from a
slider's or knob's `sc` action; the lint warns when a planned action sits on another axis.

| axis | job | Star Citizen action (map) |
|---|---|---|
| `x` | Speed limiter | `v_ifcs_speed_limiter_abs` (spaceship_movement) |
| `y` | Acceleration limiter | `v_accel_range_abs` (spaceship_movement) |
| `z` | Mining laser power | `v_mining_throttle` (spaceship_mining) |
| `rx` | Salvage beam spacing | `v_salvage_beam_spacing_abs` (spaceship_salvage) |
| `ry` | Weapon convergence | `v_weapon_convergence_distance_abs` (spaceship_weapons) |
| `rz` | Camera zoom | `v_view_dynamic_zoom_abs` (spaceship_view) |
| `slider` | spare | anything else |
| `dial` | spare | anything else |

Switching modules resets every axis to the new module's `initial` values.

## Layout rules

- 10 px grid, whole pixels. Touch targets at least 60×50, 10 px between controls.
- A `label` 20 px tall above each group of controls.
- Every interactive control has its own joystick button (1–56 works on Linux and Windows,
  up to 128 with vJoy on Windows). No two sliders/knobs on the same axis. `auto_assign` does this.
- Page `short` is the 1–4 letter soft key (FLT, CBT, PWR). Max 32 pages, 256 controls per page.
- Optional `phone` per page: {canvas, rects:{id:rect}} for a portrait phone layout.

## Game feedback (Star Citizen telemetry)

`feedback`: {signal, on[], busy[], warn[], max, unit}. A toggle with feedback taps once per
flip and follows the game. Signals: gear (retracted/deploying/deployed/retracting), vtol, landed,
lights, mode (scm/navigation…), mode.spooled, hull, shield, shield.0–7, speed, fuel, qfuel,
heading, vspeed, g, altitude, radar, boost, boost.output, boost.reserve, boost.critical,
power.<powerplants|engines|weapons|coolers|life_support|shield_generators|…>,
ifcs.<coupled|esp|gsafe|cruise|limiter|proximity|gravity|stability>,
ann.<pwr|wpn|thr|shld|cool|qdrv|radr|prox|hit|misl> (nominal/minor_on/major_on…),
decoy, noise (counts), health, oxygen, seat, in_ship, seated, ship. `list_signals` shows these
plus what a running game is sending.

## Star Citizen bindings (`sc`)

`"sc":[{"map":"spaceship_movement","action":"v_toggle_landing_system"}]` on a control records
which game action its output is for. For a dpad/stepper add `"dir":"up"` etc. Optional
`"mode":"press"|"hold"|"double_tap"` becomes SC's activationMode. `sc_actions` searches the
known action names; each says where it was seen (names change between patches, so tell the
user to check new ones in game). `export_sc_profile` writes a control profile XML from these.
For SC toggle actions use `latch: "pulse"` or a `feedback` signal, else the button stays held.

## Recreating a picture of an in-game screen or MFD

1. Read the picture: list the groups (headers), each element, its label, and whether it is a
   push button, a switch with a state light, a held button, a fader/dial, a direction pad,
   an indicator light or a bar/number readout.
2. Map the picture onto a 1120×640 canvas (or the aspect ratio the user wants), snapping
   every rect to 10 px. Keep the relative positions and sizes; enlarge tiny elements to the
   60×50 minimum. Use several pages if the screen has tabs.
3. Pick kinds (switch with light → toggle/rocker + feedback; indicator → lamp; bar → gauge;
   text heading → label or a deco frame; anything dangerous → hold with accent warn; arrow or
   hexagon buttons → `shape`; power triangle → triangle; shield square → xypad).
4. Look up actions with `sc_actions` and put them in `sc`; add `feedback` signals where the
   game reports the state. Set `skin` to the closest maker look (aegis, anvil, argo, crusader,
   drake, misc, origin, rsi, or omit for default phosphor green).
5. `save_module` with `dry_run: true` (or `edit_module` + `auto_assign`) to validate and get
   warnings, then `render_page` and compare the preview to the picture. Fix and repeat.
6. Save with `activate: true` to put it on every connected panel right away.
7. `export_sc_profile` to write the game profile; the user loads it in SC under
   Options → Keybindings → Control Profiles (or the console: `pp_rebindkeys <file name>`).

## When a kind does not fit

If the picture needs something no kind can show (a radar scope, a text display), write a
**runtime component**: `component_guide` with file "runtime", then `save_component`, then use
it as `kind: "custom"`. It loads on the panels without a rebuild or install. Only when the
user asks for a built-in kind is it real code: a TypeScript factory and CSS in
`panel/src/controls`, the kind in `crates/vfd-core/src/module.rs` and the engine. Call
`component_guide` for the step-by-step and the existing sources, then edit the repository and
rebuild (`cd panel; and npm run build`, then `cargo build`).
