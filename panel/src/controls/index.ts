import type { ControlKind } from '../types'
import { button } from './button'
import { dpad } from './dpad'
import { knob } from './knob'
import { label } from './label'
import { slider } from './slider'
import { stepper } from './stepper'
import { toggle } from './toggle'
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
  label,
}

export { resetLabelCounter } from './label'
export type { ControlContext, ControlView } from './types'
