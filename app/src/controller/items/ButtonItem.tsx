import { useState, useCallback } from 'react'
import type { SchelmItem } from '../../types/schelm'

interface Props {
  item: SchelmItem
  viewId: string
  variant?: 'tap' | 'combo'
}

async function apiAction(viewId: string, itemId: string, phase: string) {
  try {
    await fetch('/api/action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ viewId, itemId, phase }),
    })
  } catch { /* best-effort */ }
}

export default function ButtonItem({ item, viewId }: Props) {
  const [pressed, setPressed] = useState(false)

  const onDown = useCallback((e: React.PointerEvent) => {
    e.currentTarget.setPointerCapture(e.pointerId)
    setPressed(true)
    apiAction(viewId, item.id, 'start')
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
        flex items-center justify-center rounded-xl border-2 cursor-pointer select-none
        transition-all duration-75
        ${pressed
          ? 'bg-blue-600 border-blue-400 scale-95'
          : 'bg-slate-800/80 border-slate-600 hover:border-slate-400'}
      `}
      onPointerDown={onDown}
      onPointerUp={onUp}
      onPointerCancel={onUp}
    >
      <span className="text-white font-semibold text-sm text-center px-2 leading-tight select-none">
        {item.label}
      </span>
    </div>
  )
}
