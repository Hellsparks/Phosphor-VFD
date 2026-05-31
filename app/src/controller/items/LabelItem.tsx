import type { SchelmItem } from '../../types/schelm'

export default function LabelItem({ item }: { item: SchelmItem }) {
  return (
    <div
      style={{
        position: 'absolute',
        left: item.rect.x,
        top: item.rect.y,
        width: item.rect.w,
        height: item.rect.h,
      }}
      className="flex items-center text-slate-500 text-xs font-bold tracking-widest uppercase select-none"
    >
      {item.text ?? item.label}
    </div>
  )
}
