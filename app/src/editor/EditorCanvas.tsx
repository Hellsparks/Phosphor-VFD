import { useRef, useState } from 'react'
import type { SchelmModule, SchelmItem, SchelmItemType } from '../types/schelm'

const TYPE_COLORS: Record<string, string> = {
  button: 'border-blue-500 bg-blue-900/40',
  toggle: 'border-violet-500 bg-violet-900/40',
  hold:   'border-amber-500 bg-amber-900/40',
  slider: 'border-cyan-500 bg-cyan-900/40',
  label:  'border-slate-600 bg-transparent',
  image:  'border-slate-500 bg-slate-800/40',
}

interface Props {
  module: SchelmModule
  selectedId: string | null
  onSelect: (id: string | null) => void
  onMove: (id: string, x: number, y: number) => void
  onDrop: (type: SchelmItemType, x: number, y: number) => void
}

export default function EditorCanvas({ module, selectedId, onSelect, onMove, onDrop }: Props) {
  const canvasRef = useRef<HTMLDivElement>(null)
  const [dragging, setDragging] = useState<{ id: string; ox: number; oy: number } | null>(null)
  const [scale, setScale] = useState(0.8)

  function canvasCoords(e: React.PointerEvent): { x: number; y: number } | null {
    if (!canvasRef.current) return null
    const rect = canvasRef.current.getBoundingClientRect()
    return {
      x: Math.round((e.clientX - rect.left) / scale),
      y: Math.round((e.clientY - rect.top) / scale),
    }
  }

  function onCanvasPointerDown(e: React.PointerEvent) {
    if (e.target === canvasRef.current) onSelect(null)
  }

  function onItemPointerDown(e: React.PointerEvent, item: SchelmItem) {
    e.stopPropagation()
    e.currentTarget.setPointerCapture(e.pointerId)
    onSelect(item.id)
    const coords = canvasCoords(e)
    if (coords) setDragging({ id: item.id, ox: coords.x - item.rect.x, oy: coords.y - item.rect.y })
  }

  function onPointerMove(e: React.PointerEvent) {
    if (!dragging) return
    const coords = canvasCoords(e)
    if (!coords) return
    onMove(dragging.id, Math.max(0, coords.x - dragging.ox), Math.max(0, coords.y - dragging.oy))
  }

  function onPointerUp() {
    setDragging(null)
  }

  function onDragOver(e: React.DragEvent) {
    e.preventDefault()
  }

  function onDropCanvas(e: React.DragEvent) {
    e.preventDefault()
    const type = e.dataTransfer.getData('item-type') as SchelmItemType
    if (!type || !canvasRef.current) return
    const rect = canvasRef.current.getBoundingClientRect()
    const x = Math.round((e.clientX - rect.left) / scale)
    const y = Math.round((e.clientY - rect.top) / scale)
    onDrop(type, x, y)
  }

  return (
    <div className="flex-1 overflow-auto bg-[#090a10] flex items-center justify-center p-8">
      {/* Zoom controls */}
      <div className="absolute top-2 left-1/2 -translate-x-1/2 flex gap-2 z-10">
        {[0.5, 0.75, 1.0].map((s) => (
          <button key={s} onClick={() => setScale(s)}
            className={`px-2 py-0.5 rounded text-xs ${scale === s ? 'bg-cyan-700 text-white' : 'bg-slate-700 text-slate-400 hover:text-white'}`}>
            {Math.round(s * 100)}%
          </button>
        ))}
      </div>

      <div
        ref={canvasRef}
        style={{
          width: module.canvas.width,
          height: module.canvas.height,
          transform: `scale(${scale})`,
          transformOrigin: 'top left',
          position: 'relative',
          flexShrink: 0,
        }}
        className="bg-[#0d0e14] border border-slate-700 cursor-crosshair"
        onPointerDown={onCanvasPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onDragOver={onDragOver}
        onDrop={onDropCanvas}
      >
        {module.items.map((item) => {
          const isSelected = item.id === selectedId
          const colorCls = TYPE_COLORS[item.type] ?? 'border-slate-600'
          return (
            <div
              key={item.id}
              style={{
                position: 'absolute',
                left: item.rect.x,
                top: item.rect.y,
                width: item.rect.w,
                height: item.rect.h,
                cursor: 'move',
              }}
              className={`border-2 rounded-lg flex items-center justify-center text-xs text-white/80 select-none
                ${colorCls} ${isSelected ? 'ring-2 ring-white/60' : ''}`}
              onPointerDown={(e) => onItemPointerDown(e, item)}
            >
              <span className="truncate px-1 text-center leading-tight">
                {item.text ?? item.label ?? item.type}
              </span>
              {/* Resize handle */}
              {isSelected && (
                <div
                  style={{ position: 'absolute', right: -4, bottom: -4, width: 10, height: 10 }}
                  className="bg-white rounded-sm cursor-se-resize"
                  onPointerDown={(e) => {
                    e.stopPropagation()
                    e.currentTarget.setPointerCapture(e.pointerId)
                    const startW = item.rect.w, startH = item.rect.h
                    const startX = e.clientX, startY = e.clientY
                    const move = (me: PointerEvent) => {
                      const dw = Math.round((me.clientX - startX) / scale)
                      const dh = Math.round((me.clientY - startY) / scale)
                      onMove(item.id, item.rect.x, item.rect.y)
                      // Use updateItem via a custom event
                      canvasRef.current?.dispatchEvent(new CustomEvent('resize-item', {
                        bubbles: true,
                        detail: { id: item.id, w: Math.max(40, startW + dw), h: Math.max(24, startH + dh) }
                      }))
                    }
                    const up = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up) }
                    window.addEventListener('pointermove', move)
                    window.addEventListener('pointerup', up)
                  }}
                />
              )}
            </div>
          )
        })}
      </div>
    </div>
  )
}
