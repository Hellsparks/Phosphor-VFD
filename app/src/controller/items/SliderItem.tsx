import { useState, useRef, useCallback } from 'react'
import type { SchelmItem } from '../../types/schelm'

// Pixels of drag per step tap
const PX_PER_STEP = 24

export default function SliderItem({ item, viewId }: { item: SchelmItem; viewId: string }) {
  // Visual thumb position 0 (bottom) → 1 (top)
  const [thumb, setThumb] = useState(0.5)
  const lastY = useRef<number | null>(null)
  const accumulated = useRef(0)

  const fireStep = useCallback((dir: 'step-up' | 'step-down') => {
    fetch('/api/action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ viewId, itemId: item.id, phase: dir }),
    }).catch(() => {})
  }, [viewId, item.id])

  const onPointerDown = useCallback((e: React.PointerEvent) => {
    e.currentTarget.setPointerCapture(e.pointerId)
    lastY.current = e.clientY
    accumulated.current = 0
  }, [])

  const onPointerMove = useCallback((e: React.PointerEvent) => {
    if (lastY.current === null) return
    const dy = lastY.current - e.clientY  // positive = drag up = increase
    lastY.current = e.clientY
    accumulated.current += dy

    while (accumulated.current >= PX_PER_STEP) {
      accumulated.current -= PX_PER_STEP
      setThumb((v) => Math.min(1, v + 0.05))
      fireStep('step-up')
    }
    while (accumulated.current <= -PX_PER_STEP) {
      accumulated.current += PX_PER_STEP
      setThumb((v) => Math.max(0, v - 0.05))
      fireStep('step-down')
    }
  }, [fireStep])

  const onPointerUp = useCallback(() => {
    lastY.current = null
    accumulated.current = 0
  }, [])

  const trackH = item.rect.h - 40  // space for label at bottom
  const thumbY = trackH * (1 - thumb)  // invert: top = 1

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
      className="flex flex-col items-center select-none"
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
    >
      {/* Track */}
      <div
        className="relative rounded-full bg-slate-700 border border-slate-600 cursor-ns-resize"
        style={{ width: 36, height: trackH, marginTop: 4 }}
      >
        {/* Fill */}
        <div
          className="absolute bottom-0 left-0 right-0 rounded-full bg-cyan-500/60"
          style={{ height: `${thumb * 100}%`, transition: 'height 60ms' }}
        />
        {/* Thumb */}
        <div
          className="absolute left-1/2 -translate-x-1/2 w-8 h-4 rounded-full bg-cyan-400 border border-cyan-300 shadow-lg"
          style={{ top: thumbY - 8, transition: 'top 60ms' }}
        />
      </div>
      {/* Label */}
      <span className="text-slate-400 text-xs mt-2 text-center leading-tight">
        {item.label}
      </span>
    </div>
  )
}
