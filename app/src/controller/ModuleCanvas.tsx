import { useEffect, useRef, useState } from 'react'
import type { SchelmModule } from '../types/schelm'
import ItemRenderer from './items/ItemRenderer'

interface Props {
  module: SchelmModule
  viewId: string
}

export default function ModuleCanvas({ module, viewId }: Props) {
  const wrapRef = useRef<HTMLDivElement>(null)
  const [scale, setScale] = useState(1)

  useEffect(() => {
    const update = () => {
      const vw = window.innerWidth
      const vh = window.innerHeight
      setScale(Math.min(vw / module.canvas.width, vh / module.canvas.height))
    }
    update()
    window.addEventListener('resize', update)
    return () => window.removeEventListener('resize', update)
  }, [module.canvas.width, module.canvas.height])

  const cw = module.canvas.width
  const ch = module.canvas.height

  return (
    <div
      ref={wrapRef}
      className="w-screen h-screen overflow-hidden flex items-center justify-center bg-[#0d0e14]"
    >
      <div
        style={{
          width: cw,
          height: ch,
          transform: `scale(${scale})`,
          transformOrigin: 'center center',
          position: 'relative',
          backgroundImage: module.canvas.background
            ? `url(/api/modules/${module.id}/assets/${module.canvas.background})`
            : undefined,
          backgroundSize: 'cover',
        }}
      >
        {module.items.map((item) => (
          <ItemRenderer key={item.id} item={item} viewId={viewId} />
        ))}
      </div>
    </div>
  )
}
