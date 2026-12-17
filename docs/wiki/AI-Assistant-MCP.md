# AI assistant (MCP server)

`phosphor-vfd-mcp` lets an AI assistant that speaks the Model Context Protocol (Claude Code,
Claude Desktop and others) build and edit your panels. Give it a screenshot of an in-game MFD
and ask for a panel; it lays the page out, binds the controls, previews the result next to your
picture, puts it on your tablet and writes a Star Citizen control profile for the buttons.

It works on the same module library as the host (`~/.config/phosphor-vfd/modules`, or
`%APPDATA%\phosphor-vfd\modules` on Windows). When the host is running it also pushes changes
live to every connected panel.

## Set it up

Build it (Arch/CachyOS packages already include it as `/usr/bin/phosphor-vfd-mcp`):

```fish
cargo build --release -p vfd-mcp
```

Claude Code (fish):

```fish
claude mcp add --scope user phosphor-vfd -- /usr/bin/phosphor-vfd-mcp
```

Claude Desktop and other clients: add a stdio server to the client's MCP config.

```json
{"mcpServers": {"phosphor-vfd": {"command": "/usr/bin/phosphor-vfd-mcp"}}}
```

The first time it talks to a running host, the host may ask you to approve a device called
**Claude (MCP)** on the DEVICES page.

| Variable | Effect |
|---|---|
| `PHOSPHOR_VFD_CONFIG` | Use another config folder |
| `PHOSPHOR_VFD_PORT` | Host port (default 7766) |

## What it can do

| Tool | Does |
|---|---|
| `guide` | Format, kinds, layout rules, signals and the picture-to-panel steps |
| `list_modules`, `get_module` | Read the library |
| `save_module` | Create or replace a whole module (`dry_run` to only check it) |
| `edit_module` | Add, change, move or remove pages and controls; `save_as` edits a copy |
| `import_module`, `export_module`, `delete_module` | Files in and out |
| `render_page` | PNG preview of a page in a skin's colors, to compare with a picture |
| `sc_actions` | Search Star Citizen action names |
| `export_sc_profile` | Write `layout_<name>_exported.xml` for the game |
| `list_signals` | Game signal names, and live values from the host |
| `test_output` | Fire a button after a delay, to bind it in a game by hand |
| `component_guide` | How to make a new control kind, with the current sources |

Unbound controls get free joystick buttons, axes and the hat automatically when saved.
Activating a module (`activate: true`) shows it on every connected panel at once.

Prompts: `recreate_view` (a picture to a panel) and `new_component` (plan and build a control
kind that does not exist yet; the assistant edits the code in your checkout).

## Star Citizen bindings

A control can name the game action it is for:

```json
"sc": [{"map": "spaceship_movement", "action": "v_toggle_landing_system"}]
```

Dpads and steppers add `"dir": "up"` (etc.) per direction; `"mode": "press"` sets SC's
activation mode. The panel ignores `sc`; `export_sc_profile` turns it into a control profile.

1. Find which joystick number SC gives Phosphor's virtual stick (Options → Keybindings →
   Advanced, or the device list); pass it as `js_instance` (default 1).
2. Write the profile into `StarCitizen/LIVE/USER/Client/0/Controls/Mappings`
   (the tool lists the folders it finds, including Wine/Lutris installs).
3. In game: Options → Keybindings → Control Profiles, load it for the joystick. Or the console:
   `pp_rebindkeys layout_<name>_exported.xml`.

CIG does not publish the action list and names change between patches. The built-in list says
where each name was seen; check the result in game and fix any `sc` entry that did not land.
Toggle actions want `"latch": "pulse"` or a `feedback` signal, else the button stays held.
