import { useEffect, useRef } from 'react'
import { strToU8, zipSync } from 'fflate'
import type { SchelmItemType } from '../types/schelm'
import { useEditorState } from './useEditorState'
import EditorCanvas from './EditorCanvas'
import PropertiesPanel from './PropertiesPanel'

const PALETTE: { type: SchelmItemType; label: string; color: string }[] = [
  { type: 'button', label: 'Button',  color: 'border-blue-500' },
  { type: 'toggle', label: 'Toggle',  color: 'border-violet-500' },
  { type: 'hold',   label: 'Hold',    color: 'border-amber-500' },
  { type: 'slider', label: 'Slider',  color: 'border-cyan-500' },
  { type: 'label',  label: 'Label',   color: 'border-slate-500' },
  { type: 'image',  label: 'Image',   color: 'border-slate-500' },
]

export default function EditorView() {
  const { state, select, addItem, updateItem, deleteItem, updateMeta, setModule } = useEditorState()
  const { module, selectedId } = state
  const canvasWrapRef = useRef<HTMLDivElement>(null)

  const selectedItem = module.items.find((i) => i.id === selectedId) ?? null

  // Handle resize events from EditorCanvas
  useEffect(() => {
    const el = canvasWrapRef.current
    if (!el) return
    const handler = (e: Event) => {
      const { id, w, h } = (e as CustomEvent<{ id: string; w: number; h: number }>).detail
      updateItem(id, { rect: { ...module.items.find(i => i.id === id)!.rect, w, h } })
    }
    el.addEventListener('resize-item', handler)
    return () => el.removeEventListener('resize-item', handler)
  }, [module.items, updateItem])

  function exportSchelm() {
    const moduleJson = strToU8(JSON.stringify(module, null, 2))
    const zip = zipSync({ 'module.json': moduleJson })
    const blob = new Blob([zip], { type: 'application/zip' })
    const a = document.createElement('a')
    a.href = URL.createObjectURL(blob)
    a.download = `${module.name.replace(/\s+/g, '_')}.schelm`
    a.click()
    URL.revokeObjectURL(a.href)
  }

  async function importSchelm() {
    const input = document.createElement('input')
    input.type = 'file'
    input.accept = '.schelm,.zip'
    input.onchange = async () => {
      const file = input.files?.[0]
      if (!file) return
      const fd = new FormData()
      fd.append('schelm', file)
      const res = await fetch('/api/modules/preview', { method: 'POST', body: fd })
      if (!res.ok) { alert('Invalid module: ' + (await res.json()).error); return }
      // Fetch full module for editing
      const preview = await res.json() as { id: string }
      const modRes = await fetch(`/api/modules/${preview.id}`)
      if (modRes.ok) setModule(await modRes.json())
    }
    input.click()
  }

  return (
    <div className="flex h-screen bg-[#0d0e14] text-slate-200 overflow-hidden">

      {/* Left: Palette */}
      <div className="w-36 bg-[#13141c] border-r border-slate-700 flex flex-col">
        <div className="px-3 py-2 text-xs font-bold text-slate-500 uppercase tracking-widest border-b border-slate-700">
          Palette
        </div>
        <div className="p-2 space-y-1">
          {PALETTE.map(({ type, label, color }) => (
            <div
              key={type}
              draggable
              onDragStart={(e) => e.dataTransfer.setData('item-type', type)}
              className={`border ${color} rounded-lg py-2 px-3 text-xs text-center cursor-grab
                bg-slate-800/40 hover:bg-slate-700/60 select-none active:cursor-grabbing`}
            >
              {label}
            </div>
          ))}
        </div>

        <div className="mt-auto p-2 space-y-1 border-t border-slate-700">
          <button onClick={exportSchelm}
            className="w-full py-1.5 rounded bg-cyan-700 hover:bg-cyan-600 text-xs font-semibold">
            Export .schelm
          </button>
          <button onClick={importSchelm}
            className="w-full py-1.5 rounded bg-slate-700 hover:bg-slate-600 text-xs">
            Open .schelm
          </button>
          <a href="/"
            className="block w-full py-1.5 rounded bg-slate-800 hover:bg-slate-700 text-xs text-center text-slate-400">
            ← Controller
          </a>
        </div>
      </div>

      {/* Center: Canvas */}
      <div ref={canvasWrapRef} className="flex-1 relative flex flex-col overflow-hidden">
        {/* Toolbar */}
        <div className="flex items-center gap-3 px-4 py-2 bg-[#13141c] border-b border-slate-700 text-xs">
          <input
            value={module.name}
            onChange={(e) => updateMeta({ name: e.target.value })}
            className="bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white outline-none focus:border-cyan-500 w-36"
          />
          <span className="text-slate-500">by</span>
          <input
            value={module.author}
            onChange={(e) => updateMeta({ author: e.target.value })}
            className="bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white outline-none focus:border-cyan-500 w-24"
          />
          <span className="text-slate-500 ml-auto">
            {module.canvas.width} × {module.canvas.height}
          </span>
          <select
            value={`${module.canvas.width}x${module.canvas.height}`}
            onChange={(e) => {
              const [w, h] = e.target.value.split('x').map(Number)
              updateMeta({ canvas: { ...module.canvas, width: w, height: h } })
            }}
            className="bg-slate-800 border border-slate-600 rounded px-2 py-1 text-slate-300 outline-none text-xs"
          >
            <option value="1024x600">1024 × 600 (tablet landscape)</option>
            <option value="1280x720">1280 × 720</option>
            <option value="800x1280">800 × 1280 (phone portrait)</option>
            <option value="1920x1080">1920 × 1080</option>
          </select>
        </div>

        <EditorCanvas
          module={module}
          selectedId={selectedId}
          onSelect={select}
          onMove={(id, x, y) => {
            const item = module.items.find(i => i.id === id)
            if (item) updateItem(id, { rect: { ...item.rect, x, y } })
          }}
          onDrop={addItem}
        />
      </div>

      {/* Right: Properties */}
      <div className="w-56 bg-[#13141c] border-l border-slate-700">
        <div className="px-3 py-2 text-xs font-bold text-slate-500 uppercase tracking-widest border-b border-slate-700">
          Properties
        </div>
        {selectedItem ? (
          <PropertiesPanel
            item={selectedItem}
            onUpdate={(patch) => updateItem(selectedItem.id, patch)}
            onDelete={() => deleteItem(selectedItem.id)}
          />
        ) : (
          <p className="text-slate-600 text-xs p-3">Select an item or drag one from the palette.</p>
        )}
      </div>
    </div>
  )
}
