# Changelog

## Unreleased

### AI assistant (MCP server)
- New `phosphor-vfd-mcp` server (PR #5): an AI assistant can build, edit, preview and export
  panel modules, push them live to connected panels and write a Star Citizen control profile.
  See the wiki page [AI assistant (MCP)](docs/wiki/AI-Assistant-MCP.md).
- `auto_assign` follows the standard button and axis plan; the lint warns when an action sits
  on a different output, or when an output fires different actions in this or another stored
  module.
- Action catalogue updated to the game's 4.x `defaultProfile.xml` names.

### Standard button and axis plan
- One output per Star Citizen action, the same in every module, so in-game bindings never
  change when the panel switches modules. Full table: [Button and axis map](docs/wiki/Button-Map.md).
- Axes are panel-only (flight axes stay on your own stick/HOTAS): X speed limiter, Y
  acceleration limiter, Z mining laser power, RX salvage beam spacing, RY weapon convergence,
  RZ camera zoom, Slider and Dial spare.
- Buttons 1–40 flight, power, combat and shared ship actions; 41–48 mining; 49–56 salvage;
  button 5 spare. Hats 1/2 nudge the left/right salvage head. Rare actions on right Ctrl +
  numpad.
- Known risk: Star Citizen is reported to ignore joystick buttons above 50, which would hit
  salvage buttons 51–56. Untested.

### New controls
- `triangle`: drag a point for a three-way split such as the power triangle.
- `xypad`: drag a marker on a square, for shield faces.
- `deco`: non-pressable decoration (`frame` with a header tab, `rule`, `hatch`).
- Button `shape` for buttons, holds and toggles: `hex`, `chevron_left`, `chevron_right`, `tab`.
- `accent: warn` is now styled on the panel, not only in the MCP preview.

### Importable runtime components
- A control with kind `custom` names a component; the panel loads `components/<name>.js`
  (+ `.css`) from the host's config folder at runtime, so new controls need no rebuild.
- Exported modules carry the components they use; importing stores them in the components
  folder. A component can also be shared alone as `<name>.vfdc.json`.
- Host MODULES page imports component files and lists, exports and deletes components.
- MCP: `save_component`, `list_components`, `get_component`, `delete_component`,
  `export_component`; `import_module` accepts component files.

### Modules
- Mining Console and Salvage Console modules built with the MCP on the standard plan (mining
  on buttons 41–48 and axis Z, salvage on 49–56, both hats and axis RX). They live in your
  module library (`~/.config/phosphor-vfd/modules`), not in this repository.

### Fixes
- Power triangle: a corner now reaches 100 % (it stopped at 56 %).
- Panel: an unknown or failing control shows an error box instead of blanking the page (seen
  when a panel opened before an update received a module with new control kinds).
- Host: the module list refreshes when the window gets focus, so modules saved by the MCP show
  up without switching pages.

## 2.0.1
- Release titles without the `v` prefix.

## 2.0.0
- Rust + Tauri host with virtual joystick output, touch panel, layout editor, module library,
  device approval, manufacturer skins, updater, Star Citizen telemetry feedback, docs and wiki,
  live demo site. v1 removed.
