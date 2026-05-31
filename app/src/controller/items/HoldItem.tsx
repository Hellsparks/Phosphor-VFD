import { useState, useCallback } from 'react'
import type { SchelmItem } from '../../types/schelm'

export default function HoldItem({ item, viewId }: { item: SchelmItem; viewId: string }) {
  const [held, setHeld] = useState(false)

  const onDown = useCallback((e: React.PointerEvent) => {
    e.currentTarget.setPointerCapture(e.pointerId)
    setHeld(true)
    fetch('/api/action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ viewId, itemId: item.id, phase: 'start' }),
    }).catch(() => {})
  }, [viewId, item.id])

  const onUp = useCallback(() => {
    if (!held) return
    setHeld(false)
    fetch('/api/action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ viewId, itemId: item.id, phase: 'end' }),
    }).catch(() => {})
  }, [viewId, item.id, held])

  return (
    <div
      style={{
        position: 'absolute',
        left: item.rect.x,
        top: item.rect.y,
        width: item.rect.w,
        height: item.rect.h,
        touchAction: 'none',
      }}
      className={`
        flex flex-col items-center justify-center rounded-xl border-2 cursor-pointer select-none
        transition-all duration-75
        ${held
          ? 'bg-amber-500 border-amber-300 scale-95'
          : 'bg-slate-800/80 border-amber-700/60 hover:border-amber-600'}
      `}
      onPointerDown={onDown}
      onPointerUp={onUp}
      onPointerCancel={onUp}
    >
      <span className={`text-xs mb-1 select-none ${held ? 'text-amber-900' : 'text-amber-600'}`}>
        HOLD
      </span>
      <span className="text-white font-semibold text-sm text-center px-2 leading-tight select-none">
        {item.label}
      </span>
    </div>
  )
}
