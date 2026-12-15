/** Skin ids from styles/skins.css. '' is the default phosphor green. */
export const SKINS = ['', 'aegis', 'anvil', 'argo', 'crusader', 'drake', 'misc', 'origin', 'rsi'] as const

export const SKIN_NAMES: Record<string, string> = {
  '': 'PHOSPHOR (DEFAULT)',
  aegis: 'AEGIS',
  anvil: 'ANVIL',
  argo: 'ARGO',
  crusader: 'CRUSADER',
  drake: 'DRAKE',
  misc: 'MISC',
  origin: 'ORIGIN',
  rsi: 'RSI',
}
