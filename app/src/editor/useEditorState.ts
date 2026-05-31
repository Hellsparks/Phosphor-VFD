import { useState, useCallback } from 'react'
import { v4 as uuid } from 'uuid'
import type { SchelmModule, SchelmItem, SchelmItemType, SchelmBinding } from '../types/schelm'

export interface EditorState {
  module: SchelmModule
  selectedId: string | null
}

const DEFAULT_MODULE: SchelmModule = {
  format: 1,
  id: uuid(),
  name: 'New Module',
  author: 'me',
  version: '1.0.0',
  canvas: { width: 1024, height: 600 },
  items: [],
}

export function useEditorState() {
  const [state, setState] = useState<EditorState>({ module: DEFAULT_MODULE, selectedId: null })

  const setModule = useCallback((mod: SchelmModule) => {
    setState((s) => ({ ...s, module: mod }))
  }, [])

  const select = useCallback((id: string | null) => {
    setState((s) => ({ ...s, selectedId: id }))
  }, [])

  const addItem = useCallback((type: SchelmItemType, x: number, y: number) => {
    const defaults: Record<SchelmItemType, Partial<SchelmItem>> = {
      button: { label: 'Button', binding: { activation: 'tap', fallbackKeys: [] } },
      toggle: { label: 'Toggle', binding: { activation: 'tap', fallbackKeys: [] } },
      hold:   { label: 'Hold',   binding: { activation: 'hold', fallbackKeys: [] } },
      slider: { label: 'Slider', binding: { step: 'tap', fallbackKeys: [] } },
      label:  { text: 'Label' },
      image:  { src: '' },
    }
    const sizes: Record<SchelmItemType, [number, number]> = {
      button: [160, 110], toggle: [160, 110], hold: [160, 110],
      slider: [80, 280], label: [200, 30], image: [200, 150],
    }
    const [w, h] = sizes[type]
    const item: SchelmItem = {
      id: uuid(),
      type,
      rect: { x: Math.round(x), y: Math.round(y), w, h },
      ...defaults[type],
    }
    setState((s) => ({
      ...s,
      module: { ...s.module, items: [...s.module.items, item] },
      selectedId: item.id,
    }))
  }, [])

  const updateItem = useCallback((id: string, patch: Partial<SchelmItem>) => {
    setState((s) => ({
      ...s,
      module: {
        ...s.module,
        items: s.module.items.map((i) => i.id === id ? { ...i, ...patch } : i),
      },
    }))
  }, [])

  const updateBinding = useCallback((id: string, binding: SchelmBinding) => {
    setState((s) => ({
      ...s,
      module: {
        ...s.module,
        items: s.module.items.map((i) => i.id === id ? { ...i, binding } : i),
      },
    }))
  }, [])

  const deleteItem = useCallback((id: string) => {
    setState((s) => ({
      selectedId: s.selectedId === id ? null : s.selectedId,
      module: { ...s.module, items: s.module.items.filter((i) => i.id !== id) },
    }))
  }, [])

  const updateMeta = useCallback((patch: Partial<Pick<SchelmModule, 'name' | 'author' | 'version' | 'canvas'>>) => {
    setState((s) => ({ ...s, module: { ...s.module, ...patch } }))
  }, [])

  return { state, setModule, select, addItem, updateItem, updateBinding, deleteItem, updateMeta }
}
