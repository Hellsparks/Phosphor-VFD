export interface SchelmCanvas {
  width: number
  height: number
  background?: string
}

export interface SchelmRect {
  x: number
  y: number
  w: number
  h: number
}

export interface SchelmStyle {
  normal?: string
  pressed?: string
}

export type ActivationType = 'tap' | 'hold' | 'combo' | 'sequence'

export interface SequenceStep {
  keys?: string[]
  hold_ms?: number
  delay_ms?: number
}

export interface SchelmBinding {
  scAction?: string
  fallbackKeys?: string[]
  activation?: ActivationType
  keys?: string[]
  steps?: SequenceStep[]
  scActionMin?: string
  scActionMax?: string
  step?: 'tap'
}

export type SchelmItemType = 'button' | 'toggle' | 'hold' | 'slider' | 'label' | 'image'

export interface SchelmItem {
  id: string
  type: SchelmItemType
  rect: SchelmRect
  label?: string
  text?: string
  src?: string
  style?: SchelmStyle
  binding?: SchelmBinding
}

export interface SchelmModule {
  format: 1
  id: string
  name: string
  author: string
  version: string
  canvas: SchelmCanvas
  items: SchelmItem[]
}
