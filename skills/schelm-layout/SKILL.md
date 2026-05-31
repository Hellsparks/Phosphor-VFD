---
name: schelm-layout
description: >
  Author and edit control-panel layout modules (`.schelm`) for the "Star Citizen Helm"
  touch-panel app — declarative button/slider/toggle panels that fire game keybinds.
  USE THIS SKILL whenever the user asks to design, create, generate, lay out, or edit a
  control panel, HUD panel, button deck, "view", "module", "shard", or `.schelm` for
  Star Citizen (or the Helm app) — even if they don't say the word "schelm". Also use it
  when producing the `module.json` for such a panel, when placing buttons/sliders that map
  to Star Citizen actions, or when converting a description like "a flight panel with gear,
  lights, and power sliders" into a loadable layout. It encodes the exact schema, the
  hard validation rules the loader enforces (so your output actually loads), and the touch
  design constraints.
---

# Authoring `.schelm` layout modules

A `.schelm` is a **declarative** control-panel module for the Star Citizen Helm app. It is a ZIP containing a `module.json` (the layout), an `assets/` folder (art/fonts), and an optional `theme.css`. The app renders it as a touch panel; pressing items fires Star Citizen keybinds.

Your job in this skill: produce a valid `module.json` (and a list of any assets it needs) that **loads without rejection** and **feels good on a touchscreen**. The loader is strict and will reject anything that breaks the rules in §3 — generating such output wastes everyone's time, so internalize those rules first.

## 1. The package

```
name.schelm  (zip)
├─ module.json     ← you author this
├─ assets/         ← images/fonts referenced by module.json (relative paths only)
└─ theme.css       ← optional, scoped at load time
```

When you can't generate binary art, still author `module.json` referencing the intended asset filenames (e.g. `assets/btn_gear.png`) and **list those filenames** so the user (or Claude Design) can supply them. A module with no custom art is valid too — omit `style` and the app uses default button rendering.

## 2. `module.json` schema (authoritative)

```json
{
  "format": 1,
  "id": "generate-a-uuid",
  "name": "Flight Deck Mk I",
  "author": "handle",
  "version": "1.0.0",
  "canvas": { "width": 1024, "height": 600, "background": "assets/bg.webp" },
  "items": [ /* see item types below */ ]
}
```

- **Coordinate system:** origin top-left, units = pixels, inside the canvas. Every item has `rect: {x, y, w, h}`. Keep all items fully within `0..width` / `0..height`. Items must not overlap unless one is a decorative `image`/`label` behind interactive items.
- **canvas.background** is optional. If present it must point to a bundled asset.
- Pick a canvas aspect that suits the target device. Good defaults: `1024×600` (tablet landscape), `1280×720`, or `800×1280` (phone portrait).

### Item types

Every interactive item needs a `binding` (see §4). `label` and `image` are non-interactive.

```jsonc
// Momentary press (most common): fires once on tap
{ "id": "i1", "type": "button", "rect": {"x":40,"y":80,"w":160,"h":110},
  "label": "Landing Gear",
  "style": { "normal": "assets/btn.png", "pressed": "assets/btn_p.png" }, // optional
  "binding": { "scAction": "v_toggle_landing_system", "fallbackKeys": ["n"], "activation": "tap" } }

// Stateful on/off; visually latches. Use for toggles like lights/power.
{ "id": "i2", "type": "toggle", "rect": {"x":220,"y":80,"w":160,"h":110},
  "label": "Lights",
  "binding": { "scAction": "v_lights", "fallbackKeys": ["l"], "activation": "tap" } }

// Hold-while-pressed: key goes DOWN on touch, UP on release. Use for boost/afterburner.
{ "id": "i3", "type": "hold", "rect": {"x":400,"y":80,"w":160,"h":110},
  "label": "Boost",
  "binding": { "scAction": "v_afterburner", "fallbackKeys": ["shift"], "activation": "hold" } }

// Slider: emits stepped taps toward the target between two opposing actions.
{ "id": "i4", "type": "slider", "rect": {"x":600,"y":80,"w":80,"h":360},
  "label": "Engine Power",
  "binding": { "scActionMin": "v_power_decrease_engines",
               "scActionMax": "v_power_increase_engines", "step": "tap" } }

// Multi-key / emote-style action with timing.
{ "id": "i5", "type": "button", "rect": {"x":40,"y":220,"w":160,"h":110},
  "label": "Scan Ping",
  "binding": { "activation": "sequence", "steps": [
     { "keys": ["tab"], "hold_ms": 50 },
     { "delay_ms": 120 },
     { "keys": ["v"], "hold_ms": 50 } ] } }

// Modifier + key pressed together.
{ "id": "i6", "type": "button", "rect": {"x":220,"y":220,"w":160,"h":110},
  "label": "Quantum",
  "binding": { "activation": "combo", "keys": ["b"], "fallbackKeys": ["b"] } }

// Decoration / grouping label — no binding.
{ "id": "lbl", "type": "label", "rect": {"x":40,"y":40,"w":300,"h":30}, "text": "FLIGHT" }
{ "id": "dec", "type": "image", "rect": {"x":0,"y":0,"w":1024,"h":40}, "src": "assets/header.png" }
```

`activation` values: `tap` (press+release), `hold` (down on touchstart, up on touchend), `combo` (press all keys together, release reverse), `sequence` (timed `steps`).

## 3. Hard rules — the loader REJECTS modules that break these

These exist because modules are shared between strangers; the app treats every module as untrusted. Violating any of these means your output will not load:

1. **No executable or markup content.** Never emit or reference `.js`, `.mjs`, `.html`, `.htm`, `.wasm`. Layout is JSON-only; the app renders it.
2. **No SVG.** Allowed asset types only: `png`, `jpg`, `jpeg`, `webp`, `woff2`, `ttf`.
3. **Relative paths only.** Every `background`, `style`, `src` must be a relative path resolving inside `assets/`. No `http(s)://`, no absolute paths, no `..`.
4. **`theme.css` is data, not code.** No `@import`, no remote `url()`, no `expression()`, no `position: fixed`. Selectors will be auto-scoped under the module root — write plain class/element rules. Keep it minimal; prefer styling via `module.json` where possible.
5. **Valid JSON, known fields only.** Match the schema; don't invent top-level fields. Always include `format`, `id`, `name`, `version`, `canvas`, `items`.
6. **Stay in bounds.** All item rects inside the canvas.

## 4. Bindings: prefer portable `scAction` references

Star Citizen players have different keybinds. To make one module work for everyone, **bind to the semantic Star Citizen action name** (`scAction`), not a hardcoded key. At load time the app resolves it against the user's imported keybinds → their actual key.

- `scAction` = the SC action map name (e.g. `v_toggle_landing_system`, `v_lights`, `v_afterburner`).
- `fallbackKeys` = literal key(s) used if the user hasn't imported their binds. ALWAYS include a sensible fallback.
- If you're unsure of the exact action name, set your best guess in `scAction`, set a correct `fallbackKeys`, and flag it for the user to confirm. See `references/sc-actions.md` for known action names and friendly labels (if present in this skill bundle).

## 5. Touch design constraints (make it usable)

- **Minimum interactive size: 72×72 px.** Smaller targets are hard to hit mid-dogfight. Default to ~120–180 px wide buttons.
- **Spacing ≥ 16 px** between interactive items so fingers don't fat-finger neighbors.
- **Group by function** (flight / power / weapons / utility) using `label` headers and spatial clusters; mirror the cockpit's mental model.
- **Labels short and legible** — one or two words. The label is what the player scans for at a glance.
- **High contrast, dark-friendly** — this sits next to a dark game screen.
- **Don't crowd.** A panel with 8–16 well-spaced, clearly-labeled controls beats 40 tiny ones.

## 6. Output format

When asked to create a layout, produce:
1. The complete `module.json` in a fenced ```json block.
2. A short **assets needed** list: each filename referenced, with a one-line description (size + intent) so art can be produced. If no custom art, say "uses default rendering."
3. If any `scAction` is a guess, a brief **confirm bindings** note listing them.

Do not produce the ZIP yourself unless explicitly asked and tooling is available — emit the `module.json` and asset manifest; the editor/app packs the `.schelm`.

## 7. Pre-finish checklist

- [ ] Valid JSON, all required top-level fields present, `format: 1`.
- [ ] Every item rect is inside the canvas; no unintended overlaps.
- [ ] Every interactive item has a `binding` with `activation`, and a `fallbackKeys` (or full `steps`/`keys`).
- [ ] No `.js/.html/.svg`, no remote/absolute/`..` paths, allowed asset types only.
- [ ] All interactive targets ≥ 72×72 px, spacing ≥ 16 px, labels short.
- [ ] Assets-needed list provided; guessed `scAction`s flagged for confirmation.

## Example (minimal flight panel)

```json
{
  "format": 1,
  "id": "0d4f1c2a-1111-4a22-9c33-aa55bb66cc77",
  "name": "Quick Flight",
  "author": "you",
  "version": "1.0.0",
  "canvas": { "width": 1024, "height": 600 },
  "items": [
    { "id": "h1", "type": "label", "rect": {"x":40,"y":32,"w":300,"h":32}, "text": "FLIGHT" },
    { "id": "gear", "type": "button", "rect": {"x":40,"y":80,"w":170,"h":120},
      "label": "Landing Gear",
      "binding": { "scAction": "v_toggle_landing_system", "fallbackKeys": ["n"], "activation": "tap" } },
    { "id": "lights", "type": "toggle", "rect": {"x":230,"y":80,"w":170,"h":120},
      "label": "Lights",
      "binding": { "scAction": "v_lights", "fallbackKeys": ["l"], "activation": "tap" } },
    { "id": "boost", "type": "hold", "rect": {"x":420,"y":80,"w":170,"h":120},
      "label": "Boost",
      "binding": { "scAction": "v_afterburner", "fallbackKeys": ["shift"], "activation": "hold" } },
    { "id": "h2", "type": "label", "rect": {"x":40,"y":230,"w":300,"h":32}, "text": "POWER" },
    { "id": "pwr_eng", "type": "slider", "rect": {"x":40,"y":280,"w":90,"h":280},
      "label": "Engines",
      "binding": { "scActionMin": "v_power_decrease_engines", "scActionMax": "v_power_increase_engines", "step": "tap" } },
    { "id": "pwr_wep", "type": "slider", "rect": {"x":160,"y":280,"w":90,"h":280},
      "label": "Weapons",
      "binding": { "scActionMin": "v_power_decrease_weapons", "scActionMax": "v_power_increase_weapons", "step": "tap" } }
  ]
}
```

**Assets needed:** none (uses default rendering).
**Confirm bindings:** action names follow common SC conventions; verify `v_power_*` against the user's exported keybinds.
