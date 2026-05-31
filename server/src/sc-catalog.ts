export interface CatalogEntry {
  scAction: string
  label: string
  category: string
  defaultKey: string
}

export const SC_CATALOG: CatalogEntry[] = [
  // ── Flight / General ────────────────────────────────────────────────────
  { scAction: 'v_toggle_landing_system',    label: 'Toggle Landing Gear',        category: 'Flight',   defaultKey: 'n' },
  { scAction: 'v_lights',                   label: 'Toggle Lights',              category: 'Flight',   defaultKey: 'l' },
  { scAction: 'v_afterburner',              label: 'Afterburner / Boost',        category: 'Flight',   defaultKey: 'shift' },
  { scAction: 'v_toggle_vtol',              label: 'Toggle VTOL',                category: 'Flight',   defaultKey: 'k' },
  { scAction: 'v_toggle_cruise_control',    label: 'Cruise Control',             category: 'Flight',   defaultKey: 'c' },
  { scAction: 'v_flightready',              label: 'Flight Ready (Power On)',     category: 'Flight',   defaultKey: 'r' },
  { scAction: 'v_toggle_power',             label: 'Toggle Ship Power',          category: 'Flight',   defaultKey: 'u' },
  { scAction: 'v_eject',                    label: 'Eject',                      category: 'Flight',   defaultKey: '' },
  { scAction: 'v_toggle_esp',               label: 'Toggle ESP',                 category: 'Flight',   defaultKey: '' },
  { scAction: 'v_toggle_gs',                label: 'Toggle G-Safe',              category: 'Flight',   defaultKey: '' },
  { scAction: 'v_toggle_comstab',           label: 'Toggle ComStab',             category: 'Flight',   defaultKey: '' },
  { scAction: 'v_ifcs_toggle_vector_decoupling', label: 'Toggle Decoupled Mode', category: 'Flight',   defaultKey: 'p' },
  { scAction: 'v_toggle_match_target_velocity', label: 'Match Target Velocity',  category: 'Flight',   defaultKey: '' },
  { scAction: 'v_brake',                    label: 'Space Brake',                category: 'Flight',   defaultKey: 'x' },

  // ── Power ───────────────────────────────────────────────────────────────
  { scAction: 'v_power_increase_weapons',   label: 'Power → Weapons (▲)',        category: 'Power',    defaultKey: 'f5' },
  { scAction: 'v_power_decrease_weapons',   label: 'Power → Weapons (▼)',        category: 'Power',    defaultKey: '' },
  { scAction: 'v_power_increase_engines',   label: 'Power → Engines (▲)',        category: 'Power',    defaultKey: 'f6' },
  { scAction: 'v_power_decrease_engines',   label: 'Power → Engines (▼)',        category: 'Power',    defaultKey: '' },
  { scAction: 'v_power_increase_shields',   label: 'Power → Shields (▲)',        category: 'Power',    defaultKey: 'f7' },
  { scAction: 'v_power_decrease_shields',   label: 'Power → Shields (▼)',        category: 'Power',    defaultKey: '' },
  { scAction: 'v_power_preset_weapons',     label: 'Power Preset: Weapons',      category: 'Power',    defaultKey: 'f5' },
  { scAction: 'v_power_preset_engines',     label: 'Power Preset: Engines',      category: 'Power',    defaultKey: 'f6' },
  { scAction: 'v_power_preset_shields',     label: 'Power Preset: Shields',      category: 'Power',    defaultKey: 'f7' },
  { scAction: 'v_power_reset',              label: 'Reset Power (Balance)',       category: 'Power',    defaultKey: 'f8' },

  // ── Shields ─────────────────────────────────────────────────────────────
  { scAction: 'v_shield_raise_level_front', label: 'Shields → Front',            category: 'Shields',  defaultKey: 'up' },
  { scAction: 'v_shield_raise_level_back',  label: 'Shields → Rear',             category: 'Shields',  defaultKey: 'down' },
  { scAction: 'v_shield_raise_level_left',  label: 'Shields → Left',             category: 'Shields',  defaultKey: 'left' },
  { scAction: 'v_shield_raise_level_right', label: 'Shields → Right',            category: 'Shields',  defaultKey: 'right' },
  { scAction: 'v_shield_reset',             label: 'Reset Shields',              category: 'Shields',  defaultKey: '' },
  { scAction: 'v_toggle_shield_bubble',     label: 'Toggle Shield Bubble',       category: 'Shields',  defaultKey: '' },

  // ── Weapons ─────────────────────────────────────────────────────────────
  { scAction: 'v_weapon_cycle_ammo',        label: 'Cycle Ammo / Missile',       category: 'Weapons',  defaultKey: 't' },
  { scAction: 'v_weapon_toggle_firingmode', label: 'Toggle Fire Mode',           category: 'Weapons',  defaultKey: '' },
  { scAction: 'v_weapon_launch_missile',    label: 'Launch Missile',             category: 'Weapons',  defaultKey: 'space' },
  { scAction: 'v_weapon_lock_on',           label: 'Lock On / Acquire',          category: 'Weapons',  defaultKey: '' },
  { scAction: 'v_weapon_reload',            label: 'Reload',                     category: 'Weapons',  defaultKey: 'r' },
  { scAction: 'v_weapon_launch_countermeasure', label: 'Deploy Countermeasure',  category: 'Weapons',  defaultKey: '' },
  { scAction: 'v_toggle_guns',              label: 'Toggle Guns / Turret',       category: 'Weapons',  defaultKey: '' },

  // ── Targeting ───────────────────────────────────────────────────────────
  { scAction: 'v_target_nearest_hostile',   label: 'Target Nearest Hostile',     category: 'Targeting', defaultKey: 't' },
  { scAction: 'v_target_nearest_friendly',  label: 'Target Nearest Friendly',    category: 'Targeting', defaultKey: '' },
  { scAction: 'v_target_in_reticle',        label: 'Target In Reticle',          category: 'Targeting', defaultKey: '' },
  { scAction: 'v_target_cycle_hostile',     label: 'Cycle Hostile Targets',      category: 'Targeting', defaultKey: '' },
  { scAction: 'v_target_cycle_all',         label: 'Cycle All Targets',          category: 'Targeting', defaultKey: '' },
  { scAction: 'v_target_clear',             label: 'Clear Target',               category: 'Targeting', defaultKey: '' },
  { scAction: 'v_target_pin',               label: 'Pin Target',                 category: 'Targeting', defaultKey: '' },

  // ── Quantum / Travel ────────────────────────────────────────────────────
  { scAction: 'v_invoke_quantum_travel',    label: 'Quantum Travel',             category: 'Travel',   defaultKey: 'b' },
  { scAction: 'v_invoke_quantum_drive',     label: 'Spool Quantum Drive',        category: 'Travel',   defaultKey: 'b' },
  { scAction: 'v_quantum_travel_disengage', label: 'Disengage Quantum',         category: 'Travel',   defaultKey: '' },
  { scAction: 'v_toggle_quantum_interdiction', label: 'Quantum Interdiction',   category: 'Travel',   defaultKey: '' },

  // ── Scanning / Mining ───────────────────────────────────────────────────
  { scAction: 'v_toggle_scan_mode',         label: 'Toggle Scan Mode',           category: 'Scanning', defaultKey: 'tab' },
  { scAction: 'v_ping',                     label: 'Scan Ping',                  category: 'Scanning', defaultKey: 'v' },
  { scAction: 'v_toggle_mining_mode',       label: 'Toggle Mining Mode',         category: 'Mining',   defaultKey: 'm' },
  { scAction: 'v_mining_fire_laser',        label: 'Fire Mining Laser',          category: 'Mining',   defaultKey: '' },
  { scAction: 'v_mining_increase_power',    label: 'Mining Laser Power ▲',      category: 'Mining',   defaultKey: '' },
  { scAction: 'v_mining_decrease_power',    label: 'Mining Laser Power ▼',      category: 'Mining',   defaultKey: '' },

  // ── On-foot ─────────────────────────────────────────────────────────────
  { scAction: 'pc_toggle_personal_inner_thought', label: 'MobiGlas',            category: 'On-foot',  defaultKey: 'f1' },
  { scAction: 'pc_toggle_helmet',           label: 'Toggle Helmet',             category: 'On-foot',  defaultKey: '' },
  { scAction: 'pc_reload',                  label: 'Reload Weapon',             category: 'On-foot',  defaultKey: 'r' },
  { scAction: 'pc_sprint',                  label: 'Sprint',                    category: 'On-foot',  defaultKey: 'shift' },
  { scAction: 'pc_jump',                    label: 'Jump / Climb',              category: 'On-foot',  defaultKey: 'space' },
  { scAction: 'pc_crouch',                  label: 'Crouch',                    category: 'On-foot',  defaultKey: 'lctrl' },
  { scAction: 'pc_prone',                   label: 'Prone',                     category: 'On-foot',  defaultKey: 'z' },
  { scAction: 'pc_interact',                label: 'Interact',                  category: 'On-foot',  defaultKey: 'f' },
  { scAction: 'pc_fire',                    label: 'Fire Weapon',               category: 'On-foot',  defaultKey: '' },
  { scAction: 'pc_toggle_personal_hud',     label: 'Toggle HUD',                category: 'On-foot',  defaultKey: '' },
  { scAction: 'pc_heal',                    label: 'Use Medpen',                category: 'On-foot',  defaultKey: '' },
  { scAction: 'pc_change_grab',             label: 'Change Grab / Alt Interact',category: 'On-foot',  defaultKey: '' },

  // ── UI / Chat ───────────────────────────────────────────────────────────
  { scAction: 'ui_chat_open',               label: 'Open Chat',                 category: 'UI',       defaultKey: 'enter' },
  { scAction: 'ui_toggle_starmap',          label: 'Star Map',                  category: 'UI',       defaultKey: 'f2' },
  { scAction: 'ui_toggle_scoreboard',       label: 'Scoreboard',                category: 'UI',       defaultKey: 'tab' },
  { scAction: 'ui_screenshot',              label: 'Screenshot',                category: 'UI',       defaultKey: 'f12' },
]

export function searchCatalog(query: string, category?: string): CatalogEntry[] {
  const q = query.toLowerCase()
  return SC_CATALOG.filter((e) => {
    if (category && e.category !== category) return false
    return (
      e.label.toLowerCase().includes(q) ||
      e.scAction.toLowerCase().includes(q) ||
      e.category.toLowerCase().includes(q)
    )
  })
}

export function catalogCategories(): string[] {
  return [...new Set(SC_CATALOG.map((e) => e.category))]
}

export function lookupAction(scAction: string): CatalogEntry | undefined {
  return SC_CATALOG.find((e) => e.scAction === scAction)
}
