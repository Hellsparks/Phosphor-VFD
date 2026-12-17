---
name: phosphor-panels
description: Make skins (themes), new control kinds and panel modules for Phosphor VFD, the touch cockpit panel for Star Citizen. Use when asked to add or change a theme/skin, add a panel element or control type, or write or edit a module layout JSON.
---

# Phosphor VFD: skins, controls and modules

Phosphor VFD is a Rust + Tauri host that serves a touch panel (Vite + TypeScript, no framework)
to phones and tablets. The panel lives in `panel/src`. Pick the section for the job, follow it,
then run the checks at the end. Keep changes inside the layer the job belongs to.

## The CSS framework (read first)

`panel/src/styles/index.css` fixes the cascade layer order:

```
reset → tokens → base → controls → skin → module
```

- `styles/tokens.css`: every color, font and shape value as a `--vfd-*` custom property.
- `styles/base.css`: bezel, soft keys, screen, header, log strip, overlays.
- `controls/<kind>.css`: one file per control kind, selectors keyed on `[data-kind]`,
  `[data-state]` and `[data-game]` only. No ids, no inline styles.
- `styles/skins.css`: skins. A skin overrides tokens only, under `[data-skin='id']`.
- Later layers win regardless of specificity, so never use `!important` to fix ordering
  (the one exception is `prefers-reduced-motion`).
- State lives in data attributes set by the control's TypeScript, never in classes.

## Make a skin (theme)

1. In `panel/src/styles/skins.css`, copy an existing `[data-skin='…']` block inside
   `@layer skin` and give it a lowercase id.
2. Set the color tokens. `--vfd-fg-rgb` must be the same color as `--vfd-fg` written as
   `R G B` numbers, because the derived tokens (`--vfd-line`, `--vfd-fill`, `--vfd-glow`) use it.
   - Phosphor: `--vfd-fg`, `--vfd-fg-rgb`, `--vfd-fg-hi` (brightest text), `--vfd-dim`,
     `--vfd-dimmer`, `--vfd-ink` (text on a lit fill, near black).
   - Warnings: `--vfd-warn`, `--vfd-warn-rgb`. Keep warn clearly different from `--vfd-fg`
     (an amber skin needs a red warn).
   - Glass and bezel: `--vfd-screen`, `--vfd-screen-edge`, `--vfd-bezel-top`,
     `--vfd-bezel-bottom`, `--vfd-key-bg`, `--vfd-key-edge`, `--vfd-key-fg`.
3. Set the shape tokens to give it character: `--vfd-radius`, `--vfd-key-radius`,
   `--vfd-border`, `--vfd-bracket` (corner bracket size, `0px` hides them), `--vfd-bracket-w`,
   `--vfd-weight`, `--vfd-track`, `--vfd-glow`, `--vfd-scanline-alpha` (0 for clean glass).
4. Add the id to `SKINS` and a display name to `SKIN_NAMES` in `panel/src/skins.ts`.
   The editor's skin picker and the styleguide read that list.
5. Add a row to the skins table in `docs/wiki/Themes.md`.

Rules: contrast of `--vfd-fg` and `--vfd-dim` on `--vfd-screen` must stay readable (aim for
WCAG AA 4.5:1 for `--vfd-dim` text). Manufacturer-inspired skins use colors and shapes only:
no logos, game art or copied UI.

## Make a new control kind

A control is one factory, one CSS file and one registry line, plus the kind in both type
mirrors and the server engine.

1. `panel/src/controls/<kind>.ts`: export a `ControlFactory`
   (`(def, ctx) => ({ el, set?, signal? })`).
   - Build the root with `shell(def)` (a `<button>`) or `shell(def, 'div')` for display-only
     controls; it sets `data-kind`, `data-out`, `data-accent`, `data-id`.
   - Send input only through `ctx.send(...)` (`press`, `toggle`, `axis` or `dir` messages) and
     call `ctx.haptic()` on touch. Use `onPress` from `../dom` for pointer handling.
   - `set(v)` applies host state (shared across devices). `signal(v)` applies the game value
     named in `def.feedback` (`undefined` means no game data). Use `lit()` and `gauge()` from
     `controls/feedback.ts` to read feedback the same way as other controls.
   - Expose state as `el.dataset.state` (and `el.dataset.game` for game state).
2. `panel/src/controls/<kind>.css`: wrap in `@layer controls { … }`, select on
   `.vfd-ctl[data-kind='<kind>']`, use tokens only (no raw colors). If the control should
   not have corner brackets, hide `::before` / `::after` for its kind.
3. Import the CSS in `panel/src/styles/index.css` after the other control files.
4. Register it in `panel/src/controls/index.ts`.
5. Add the kind to `ControlKind` in `panel/src/types.ts` and in
   `crates/vfd-core/src/module.rs` (enum, `is_interactive`, validation in `check_control`).
6. Handle its client messages in `crates/vfd-server/src/engine.rs` (reuse an existing arm when
   it behaves like one, e.g. knob is handled like slider).
7. Editor: add it to `KINDS` and `SIZES` (and `defaultOutput` if special) in
   `panel/src/editor/model.ts`.
8. Add samples in every state to `SAMPLES` in `panel/src/styleguide.ts`.

## Write or edit a module

Modules are JSON, `format: 2`; the bundled one is `modules/flight-deck.json`. Field reference:
`docs/wiki/Controls.md`. Signals: `docs/wiki/Star-Citizen-Feedback.md`.

- Pages use a fixed canvas (1120×640 is the standard tablet size); controls have pixel `rect`s
  on a 10 px grid. Keep touch targets at least 60×50 and leave 10 px between controls.
- Section headers are `label` controls 20 px tall above each group.
- Every interactive control needs a unique id and a unique joystick button (1–56 is safe on
  Linux). Sliders and knobs need an axis; no two controls share an axis.
- For Star Citizen toggle actions use `latch: "pulse"`, or add `feedback` so the switch follows
  the game. Lamps and gauges need `feedback` and `output: {"out": "none"}`.
- Optional `phone` per page: its own canvas and rects for portrait phones.
- Optional `sc` per control: the Star Citizen actions it is for (`[{"map","action","dir?","mode?"}]`).
  The `phosphor-vfd-mcp` server (`crates/vfd-mcp`) writes a game control profile from these.

## Checks (run all before finishing)

```fish
cd panel; and npx tsc --noEmit; and npm run build; and cd ..
cargo test --workspace --exclude phosphor-vfd
cargo clippy --workspace --all-targets
```

Then look at it: `env VFD_TELEMETRY=mock cargo run -p vfd-server --bin vfd-headless -- --dry-run`
and open `http://localhost:7766/styleguide` (every control, every state, every skin) and the
panel link it prints. Lamps and gauges move with mock data. Take a screenshot and check the
new skin or control in all states before calling it done.
