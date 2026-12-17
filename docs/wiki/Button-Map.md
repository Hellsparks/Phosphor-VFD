# Button and axis map (Star Citizen)

Every Star Citizen action has **one fixed output in every module**, so you bind the game once
and it keeps working when the panel switches between Flight Deck, Combat, Mining, Salvage or any
module you make. Shared actions (power, lights, doors, scan mode) sit on the same button in all
of them.

The source of truth is the code: buttons, hats and keys in
[`crates/vfd-mcp/src/buttons.rs`](https://github.com/Hellsparks/Phosphor-VFD/blob/main/crates/vfd-mcp/src/buttons.rs), axes in
[`crates/vfd-mcp/src/axes.rs`](https://github.com/Hellsparks/Phosphor-VFD/blob/main/crates/vfd-mcp/src/axes.rs). The MCP `auto_assign` tool
follows this plan and the lint warns when a control's action sits somewhere else. Action names
come from the game's `defaultProfile.xml` (4.x LIVE, 2026).

Budget: the Linux virtual joystick has **8 axes, 56 buttons and 2 hats**. Buttons 1–40 are
flight, power, combat and shared ship actions, 41–48 mining, 49–56 salvage, button 5 is spare.
The hats nudge the salvage heads. Rare actions are **right Ctrl + numpad** keys, which Star
Citizen leaves unbound by default.

> ⚠ **Buttons above 50.** Star Citizen has been reported to ignore joystick buttons above 50
> ([RSI Spectrum: "Allow joysticks with more than 50 buttons"](https://robertsspaceindustries.com/spectrum/community/SC/forum/50264/thread/allow-joysticks-with-more-than-50-buttons-and-more)).
> If buttons 51–56 (salvage fire left/right/fracture/disintegrate, gimbal mode, reset gimbal)
> do not register when you bind them in game, that limit is the cause. Not yet tested here.

## Axes

Flight axes (pitch, yaw, roll, strafes, throttle) belong on your own stick or HOTAS, which the
game sees as a separate device, so none are planned here. The panel's axes are for panel-only
jobs. Switching modules resets every axis to the new module's `initial` value.

| axis | job | Star Citizen action | action map |
|---|---|---|---|
| X | Speed limiter | `v_ifcs_speed_limiter_abs` | spaceship_movement |
| Y | Acceleration limiter | `v_accel_range_abs` | spaceship_movement |
| Z | Mining laser power | `v_mining_throttle` | spaceship_mining |
| RX | Salvage beam spacing | `v_salvage_beam_spacing_abs` | spaceship_salvage |
| RY | Weapon convergence | `v_weapon_convergence_distance_abs` | spaceship_weapons |
| RZ | Camera zoom | `v_view_dynamic_zoom_abs` | spaceship_view |
| Slider | spare | anything else | — |
| Dial | spare | anything else | — |

## Buttons

⚠ = above 50, see the warning at the top.

| button | group | Star Citizen action | action map |
|---:|---|---|---|
| 1 | Flight | `v_ifcs_vector_decoupling_toggle` | spaceship_movement |
| 2 | Flight | `v_ifcs_toggle_gforce_safety` | spaceship_movement |
| 3 | Flight | `v_ifcs_speed_limiter_toggle` | spaceship_movement |
| 4 | Combat | `v_weapon_gimbals_state_toggle` | spaceship_weapons |
| 5 | spare | — | — |
| 6 | Flight | `v_ifcs_toggle_esp` | spaceship_movement |
| 7 | Flight | `v_view_freelook_mode` | spaceship_view |
| 8 | Power | `v_engineering_assignment_weapons_increase` | spaceship_power |
| 9 | Power | `v_engineering_assignment_shields_increase` | spaceship_power |
| 10 | Power | `v_engineering_assignment_engine_increase` | spaceship_power |
| 11 | Power | `v_power_throttle_down` | spaceship_power |
| 12 | Power | `v_power_throttle_up` | spaceship_power |
| 13 | Power | `v_engineering_assignment_reset` | spaceship_power |
| 14 | Targeting | `v_target_pin_selected` | spaceship_targeting |
| 15 | Targeting | `v_target_cycle_pinned_back` | spaceship_targeting_advanced |
| 16 | Targeting | `v_target_cycle_pinned_fwd` | spaceship_targeting_advanced |
| 17 | Targeting | `v_target_cycle_hostile_back` | spaceship_targeting_advanced |
| 18 | Targeting | `v_target_under_reticle` | spaceship_targeting_advanced |
| 19 | Targeting | `v_target_cycle_hostile_reset` | spaceship_targeting_advanced |
| 20 | Targeting | `v_target_cycle_hostile_fwd` | spaceship_targeting_advanced |
| 21 | Targeting | `v_target_cycle_subitem_back` | spaceship_targeting_advanced |
| 22 | Targeting | `v_target_cycle_subitem_fwd` | spaceship_targeting_advanced |
| 23 | Targeting | `v_target_cycle_subitem_reset` | spaceship_targeting_advanced |
| 24 | Targeting | `v_target_cycle_friendly_back` | spaceship_targeting_advanced |
| 25 | Targeting | `v_target_cycle_friendly_fwd` | spaceship_targeting_advanced |
| 26 | Shields | `v_shield_reset_level` | spaceship_defensive |
| 27 | Ship | `v_lock_all_doors` | spaceship_general |
| 28 | Ship | `v_unlock_all_doors` | spaceship_general |
| 29 | Ship | `v_toggle_scan_mode` | seat_general |
| 30 | Power | `v_power_toggle` | spaceship_power |
| 31 | Power | `v_power_toggle_shields` | spaceship_power |
| 32 | Power | `v_power_toggle_thrusters` | spaceship_power |
| 33 | Power | `v_power_toggle_weapons` | spaceship_power |
| 34 | Ship | `v_lights` | lights_controller |
| 35 | Ship | `v_open_all_doors` | spaceship_general |
| 36 | Ship | `v_close_all_doors` | spaceship_general |
| 37 | Shields | `v_shield_raise_level_forward` | spaceship_defensive |
| 38 | Shields | `v_shield_raise_level_back` | spaceship_defensive |
| 39 | Shields | `v_shield_raise_level_left` | spaceship_defensive |
| 40 | Shields | `v_shield_raise_level_right` | spaceship_defensive |
| 41 | Mining | `v_toggle_mining_mode` | seat_general |
| 42 | Mining | `v_toggle_mining_laser_fire` | spaceship_mining |
| 43 | Mining | `v_toggle_mining_laser_type` | spaceship_mining |
| 44 | Mining | `v_mining_use_consumable1` | spaceship_mining |
| 45 | Mining | `v_mining_use_consumable2` | spaceship_mining |
| 46 | Mining | `v_mining_use_consumable3` | spaceship_mining |
| 47 | Mining | `v_jettison_volatile_cargo` | spaceship_mining |
| 48 | Mining | `v_mining_use_permanent_modifier` | spaceship_mining |
| 49 | Salvage | `v_toggle_salvage_mode` | seat_general |
| 50 | Salvage | `v_salvage_toggle_fire_focused` | spaceship_salvage |
| 51 ⚠ | Salvage | `v_salvage_toggle_fire_left` | spaceship_salvage |
| 52 ⚠ | Salvage | `v_salvage_toggle_fire_right` | spaceship_salvage |
| 53 ⚠ | Salvage | `v_salvage_toggle_fire_fracture` | spaceship_salvage |
| 54 ⚠ | Salvage | `v_salvage_toggle_fire_disintegrate` | spaceship_salvage |
| 55 ⚠ | Salvage | `v_salvage_toggle_gimbal_mode` | spaceship_salvage |
| 56 ⚠ | Salvage | `v_salvage_reset_gimbal` | spaceship_salvage |

## Hats (salvage head nudges)

Hat 1 moves the left head, hat 2 the right head.

| hat | direction | Star Citizen action |
|---|---|---|
| 1 | up | `v_salvage_nudge_up__left` |
| 1 | down | `v_salvage_nudge_down__left` |
| 1 | left | `v_salvage_nudge_left__left` |
| 1 | right | `v_salvage_nudge_right__left` |
| 2 | up | `v_salvage_nudge_up__right` |
| 2 | down | `v_salvage_nudge_down__right` |
| 2 | left | `v_salvage_nudge_left__right` |
| 2 | right | `v_salvage_nudge_right__right` |

## Keyboard combos (rare actions)

Right Ctrl plus a numpad key (and Right Ctrl + Home for the scan trigger).

| keys | group | Star Citizen action | action map |
|---|---|---|---|
| `rctrl + np1` | Salvage | `v_salvage_focus_all_heads` | spaceship_salvage |
| `rctrl + np2` | Salvage | `v_salvage_focus_left` | spaceship_salvage |
| `rctrl + np3` | Salvage | `v_salvage_focus_right` | spaceship_salvage |
| `rctrl + np4` | Salvage | `v_salvage_focus_fracture` | spaceship_salvage |
| `rctrl + np5` | Salvage | `v_salvage_focus_disintegrate` | spaceship_salvage |
| `rctrl + np6` | Salvage | `v_salvage_cycle_modifiers_left` | spaceship_salvage |
| `rctrl + np7` | Salvage | `v_salvage_cycle_modifiers_right` | spaceship_salvage |
| `rctrl + np8` | Salvage | `v_salvage_cycle_modifiers_focused` | spaceship_salvage |
| `rctrl + np9` | Salvage | `v_salvage_cycle_modifiers_structural` | spaceship_salvage |
| `rctrl + np0` | Salvage | `v_salvage_toggle_beam_spacing_axis` | spaceship_salvage |
| `rctrl + npplus` | Scanning | `v_inc_scan_focus_level` | spaceship_scanning |
| `rctrl + npminus` | Scanning | `v_dec_scan_focus_level` | spaceship_scanning |
| `rctrl + npmul` | Scanning | `v_ui_next_scan_tab` | spaceship_scanning |
| `rctrl + npdiv` | Scanning | `v_ui_prev_scan_tab` | spaceship_scanning |
| `rctrl + npdot` | Scanning | `v_ui_next_contact` | spaceship_scanning |
| `rctrl + npenter` | Scanning | `v_ui_prev_contact` | spaceship_scanning |
| `rctrl + home` | Scanning | `v_scanning_trigger_scan` | spaceship_scanning |

## Adding an action that is not in the plan

A control whose action is not planned gets the spare button 5 first, then a button above 56
(Windows/vJoy only, up to 128). To make it permanent, add a row to `PLAN` in `buttons.rs` and
regenerate the table in `guide.md`; the `plan_is_one_to_one_and_fits` test checks that no
button or action is used twice and that every button 1–56 is either planned or spare.
