# Themes

![Skins](https://raw.githubusercontent.com/Hellsparks/Phosphor-VFD/main/docs/images/skins.png)

Try them all in the [live demo](https://hellsparks.github.io/Phosphor-VFD/) (skin picker in the top bar).

Every module can pick a **skin** in the editor (MODULE section) or with `"skin"` in its JSON.

| Skin | Look |
|---|---|
| *(default)* Phosphor | Green-teal VFD phosphor |
| `aegis` | Cold military blue, thin precise lines |
| `anvil` | Pale green on olive, heavy frames |
| `argo` | Utility yellow on black, no brackets |
| `crusader` | Airline white and sky blue, soft corners |
| `drake` | Salvaged amber, rough, red warnings |
| `misc` | Industrial green with lime |
| `origin` | Champagne gold, rounded, no scanlines |
| `rsi` | Ice white with a cyan edge |

These are original looks inspired by Star Citizen's ship makers. No game art or logos are used.

## How styling is built

The panel CSS uses cascade layers, in this order:

```
reset → tokens → base → controls → skin → module
```

- **tokens** (`panel/src/styles/tokens.css`): every color, font and shape value as a CSS variable.
- **controls**: one CSS file per control kind, keyed on `[data-kind]` and `[data-state]`.
- **skin** (`panel/src/styles/skins.css`): a skin only overrides tokens, scoped to `[data-skin='name']`.

Because skins only change tokens, every control works in every skin.

## Make a skin

1. Copy a block in `skins.css`, rename it `[data-skin='mine']`.
2. Set at least `--vfd-fg` and `--vfd-fg-rgb` (same color as numbers), `--vfd-fg-hi`, `--vfd-dim`,
   `--vfd-dimmer`, `--vfd-ink`. Shape tokens: `--vfd-radius`, `--vfd-key-radius`, `--vfd-border`,
   `--vfd-bracket` (0 hides corner brackets), `--vfd-bracket-w`, `--vfd-weight`,
   `--vfd-scanline-alpha`.
3. Add the id to `panel/src/skins.ts`.
4. Check it at `http://localhost:7766/styleguide`, which shows every control in every state and skin.

The repository has an AI skill for this in `skills/phosphor-panels/`.
