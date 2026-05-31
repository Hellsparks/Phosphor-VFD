# Star Citizen action reference (seed)

This file maps common Star Citizen action-map names to friendly labels and default keys,
for use as `scAction` values when authoring `.schelm` modules. It is a **seed** — the
authoritative source is the user's own exported keybind XML
(`layout_NAME_exported.xml` from Options → Keybindings, or console
`pp_rebindkeys export all mybindings`), parsed by the Helm app into a searchable index.

When an action you need isn't listed here, use your best-guess action name in `scAction`,
set a correct `fallbackKeys`, and flag it for the user to confirm against their export.

> Replace/expand this table from a real exported `ActionMaps` XML for full coverage.
> Action names and defaults shift between game patches — always verify against the
> user's current export rather than trusting this seed.

| scAction | Friendly label | Category | Default key |
|---|---|---|---|
| v_toggle_landing_system | Toggle Landing Gear | Flight | n |
| v_lights | Toggle Lights | Flight | l |
| v_afterburner | Afterburner / Boost | Flight | shift |
| v_toggle_vtol | Toggle VTOL | Flight | k |
| v_toggle_cruise_control | Cruise Control | Flight | c |
| v_flightready | Flight Ready (power on) | Flight | r |
| v_toggle_power | Toggle Ship Power | Power | u |
| v_power_increase_weapons | Power → Weapons (increase) | Power | f5 |
| v_power_decrease_weapons | Power → Weapons (decrease) | Power | — |
| v_power_increase_engines | Power → Engines (increase) | Power | f6 |
| v_power_decrease_engines | Power → Engines (decrease) | Power | — |
| v_power_increase_shields | Power → Shields (increase) | Power | f7 |
| v_power_decrease_shields | Power → Shields (decrease) | Power | — |
| v_shield_raise_level_front | Shields → Front | Shields | up |
| v_shield_raise_level_back | Shields → Rear | Shields | down |
| v_weapon_cycle_ammo | Cycle Ammo / Missile | Weapons | t |
| v_target_nearest_hostile | Target Nearest Hostile | Targeting | t |
| v_invoke_quantum_travel | Quantum Travel | Travel | b |
| v_invoke_quantum_drive | Spool Quantum Drive | Travel | b |
| v_toggle_scan_mode | Toggle Scan Mode | Scanning | tab |
| v_toggle_mining_mode | Toggle Mining Mode | Mining | m |
| pc_toggle_personal_inner_thought | MobiGlas | On-foot | f1 |
