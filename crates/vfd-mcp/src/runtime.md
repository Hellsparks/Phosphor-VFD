# Runtime components (no rebuild, no install)

A runtime component is a new control type written as one ES module (plus an optional
stylesheet) and saved with `save_component`. The host serves it from
`<config>/components/<name>.js` and `.css`; panels load it the next time a module loads, and
`save_component` reloads connected panels right away. Use it for any control the built-in
kinds do not cover. Only change the repository (built-in kinds) when the user asks.

## Use it in a module

```json
{"id":"pwr","kind":"custom","component":"power-ring","label":"Power","rect":{"x":20,"y":140,"w":300,"h":260},
 "output":{"out":"joy_button","button":13},
 "dirs":{"left":{"out":"joy_button","button":8},"right":{"out":"joy_button","button":9}},
 "props":{"steps":4},
 "sc":[{"map":"spaceship_power","action":"v_engineering_assignment_reset"}]}
```

- `output`: what `press` messages fire (held between down and up), or an axis for `axis` messages.
- `dirs` (up/down/left/right): what `dir` messages fire. Up to four extra digital outputs.
- `props`: free JSON settings, read as `def.props` (under 16 KB).
- `feedback`: a game signal; the component's `signal(v)` gets its value.
- `auto_assign` gives a custom control with no output and no dirs one joystick button.

## Write the file

```js
// default export: (def, ctx) => ({ el, set?, signal? })
export default (def, ctx) => {
  const el = ctx.shell(def, 'div')            // root with data-kind="custom", data-id, accent, shape
  const dot = ctx.h('span', { class: 'pr-dot' })
  el.append(ctx.h('span', { class: 'vfd-lbl' }, def.label), dot)
  ctx.onPress(el, () => { ctx.haptic(); ctx.send({ t: 'press', id: def.id, down: true }) },
                  () => ctx.send({ t: 'press', id: def.id, down: false }))
  return {
    el,
    set(v) { el.dataset.state = v === true ? 'on' : '' },          // shared host state
    signal(v) { el.dataset.game = ctx.lit(def.feedback, v) },      // game value, undefined = no game
  }
}
```

`ctx` has:
- `send(msg)`: `{t:'press', id, down}`, `{t:'dir', id, dir, down}`, `{t:'axis', id, v}` (0..1),
  `{t:'toggle', id, on}`. Always send the matching `down:false` after a `down:true`.
- `tap(dir?)`: one press and release of `dirs[dir]`, or of `output` when dir is omitted.
- `sequence([...dirs or 'output'], tapMs=45, gapMs=70)`: taps in order, one at a time
  (the power triangle's reset-then-corners pattern). A new sequence cancels the old one.
- `haptic()`, `h(tag, attrs, ...children)`, `shell(def, 'button'|'div')`, `outTag(def)`,
  `onPress(el, down, up)` (pointer capture, multi-touch safe), `lit(feedback, value)`.

Rules:
- No imports: everything comes through `ctx`. No network calls, no `eval`, no timers that
  outlive the control. Keep it under 256 KB.
- The panel positions the wrapper; size your root to fill it (`.vfd-custom > *` already does).
- Put state in `data-*` attributes and style them in the CSS, like the built-in controls.

## Write the stylesheet

It is loaded into the `controls` cascade layer, so skins still restyle it. Select on
`[data-component='<name>']` or your own class prefix, and use the tokens only:
`--vfd-fg`, `--vfd-fg-rgb`, `--vfd-fg-hi`, `--vfd-dim`, `--vfd-line`, `--vfd-line-soft`,
`--vfd-fill`, `--vfd-fill-on`, `--vfd-warn`, `--vfd-warn-rgb`, `--vfd-screen`, `--vfd-ink`,
`--vfd-font`, `--vfd-mono`, `--vfd-radius`, `--vfd-glow`.

```css
.pr-dot { width: 14px; height: 14px; border: 1.5px solid var(--vfd-fg-hi); background: var(--vfd-screen); }
[data-id][data-state='on'] .pr-dot { background: var(--vfd-fg); box-shadow: var(--vfd-glow); }
```

## Share it

- `export_module` writes the module with every component it uses inside (`components`), so one
  file is the whole panel. Importing it (host MODULES page or `import_module`) stores the
  components too.
- `export_component` writes one component as `<name>.vfdc.json`; import it the same way.
- Importing a component with a name that already exists replaces it.

## Check it

1. `save_component` (it reloads the panels), then `save_module` with the control.
2. Open the panel (or ask the user to look). A load error shows in a red-bordered box with
   the message; fix and save again.
3. `render_page` draws custom controls as a box with the component name only.
