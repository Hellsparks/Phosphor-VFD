# Editor and modules

![Editor](https://raw.githubusercontent.com/Hellsparks/Phosphor-VFD/main/docs/images/editor.png)

A **module** is one panel layout: pages of controls, each control with an output. The host
keeps a library of modules and one is active on every panel. Saving with **SAVE + USE** swaps it
on all connected panels at once, without a reload.

## Editing

- Add controls from the palette on the left. New controls land in free space.
- Drag to move, drag the corner to resize. Arrow keys nudge, Shift for 1 px. Del removes,
  Ctrl+D duplicates, Ctrl+Z undoes.
- The inspector on the right sets label, id, kind, size, output and the GAME signal.
- **NEXT FREE** picks a joystick button no other control uses.
- Page tabs at the top; **+** adds a page. Pages also have a soft-key label (up to 4 letters).
- The MODULE section sets the name and the [[skin|Themes]].
- The built-in Flight Deck is always saved as a copy, so updates never overwrite your edits.

The editor also opens in a normal browser: `vfd-headless` prints its link.

## Files

Modules are JSON (`format: 2`). Import `.json` or old v1 `.schelm` files on the MODULES
page (v1 files are converted). Export saves to your Downloads folder.

```json
{
  "format": 2, "id": "my-deck", "name": "My Deck", "author": "me", "version": "1.0.0",
  "skin": "drake",
  "pages": [{
    "id": "flt", "name": "Flight", "short": "FLT", "canvas": {"w": 1120, "h": 640},
    "controls": [
      {"id": "gear", "kind": "toggle", "label": "Gear",
       "rect": {"x": 0, "y": 0, "w": 140, "h": 96},
       "output": {"out": "joy_button", "button": 4},
       "feedback": {"signal": "gear", "on": ["deployed"], "busy": ["deploying", "retracting"]}}
    ]
  }]
}
```

All fields are described in [[Controls and outputs|Controls]]. A page may also carry a
`phone` layout (its own canvas and rects) used on narrow portrait screens.
