import type { ControlKind } from '../types'
import { button } from './button'
import { dpad } from './dpad'
import { gauge } from './gauge'
import { knob } from './knob'
import { label } from './label'
import { lamp } from './lamp'
import { slider } from './slider'
import { stepper } from './stepper'
import { toggle } from './toggle'
import { triangle } from './triangle'
import type { ControlFactory } from './types'

/** Registry. A new control type is one factory + one CSS file + one line here. */
export const controls: Record<ControlKind, ControlFactory> = {
  button,
  hold: button,
  toggle,
  rocker: toggle,
  slider,
  dpad,
  knob,
  stepper,
  triangle,
  lamp,
  gauge,
  label,
}

export { resetLabelCounter } from './label'
export type { ControlContext, ControlView } from './types'
