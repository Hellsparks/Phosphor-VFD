import { useState, useCallback } from 'react'
import type { SchelmItem } from '../../types/schelm'

export default function ToggleItem({ item, viewId }: { item: SchelmItem; viewId: string }) {
  const [on, setOn] = useState(false)
  const [pressed, setPressed] = useState(false)

  const onDown = useCallback((e: React.PointerEvent) => {
    e.currentTarget.setPointerCapture(e.pointerId)
    setPressed(true)
    setOn((v) => !v)
    fetch('/api/action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ viewId, itemId: item.id, phase: 'start' }),
    }).catch(() => {})
  }, [viewId, item.id])

  const onUp = useCallback(() => setPressed(false), [])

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
        ${on
          ? 'bg-violet-700 border-violet-400'
          : 'bg-slate-800/80 border-slate-600'}
        ${pressed ? 'scale-95' : ''}
      `}
      onPointerDown={onDown}
      onPointerUp={onUp}
      onPointerCancel={onUp}
    >
      <div className={`w-2 h-2 rounded-full mb-2 ${on ? 'bg-violet-300' : 'bg-slate-600'}`} />
      <span className="text-white font-semibold text-sm text-center px-2 leading-tight select-none">
        {item.label}
      </span>
    </div>
  )
}
