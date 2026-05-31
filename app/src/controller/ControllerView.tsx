import { useState } from 'react'
import { useActiveModule } from '../hooks/useActiveModule'
import ModuleCanvas from './ModuleCanvas'
import ViewSwitcher from './ViewSwitcher'

export default function ControllerView() {
  const { module, viewId } = useActiveModule()
  const [showSwitcher, setShowSwitcher] = useState(false)

  async function switchView(id: string) {
    await fetch('/api/active-view', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ id }),
    }).catch(() => {})
    // The useActiveModule hook will pick up the change on its next poll
  }

  return (
    <div className="relative w-screen h-screen overflow-hidden bg-[#0d0e14]">
      {/* Module canvas */}
      {module && viewId
        ? <ModuleCanvas module={module} viewId={viewId} />
        : (
          <div className="flex items-center justify-center h-full text-slate-500">
            <div className="text-center space-y-2">
              <div className="text-lg font-bold text-slate-300">Phosphor VFD</div>
              <div className="text-sm">Connecting…</div>
            </div>
          </div>
        )
      }

      {/* Top-right controls */}
      <div className="absolute top-2 right-2 z-40 flex gap-1">
        <a href="/tools"
          className="w-8 h-8 rounded-md bg-slate-800/70 hover:bg-slate-700 flex items-center justify-center text-slate-400 hover:text-white text-sm"
          title="Item Finder">🔍</a>
        <a href="/editor"
          className="w-8 h-8 rounded-md bg-slate-800/70 hover:bg-slate-700 flex items-center justify-center text-slate-400 hover:text-white text-sm"
          title="Layout Editor">✏️</a>
        <button
          onClick={() => setShowSwitcher(true)}
          className="w-8 h-8 rounded-md bg-slate-800/70 hover:bg-slate-700 flex items-center justify-center text-slate-400 hover:text-white text-lg leading-none"
          aria-label="Switch module"
        >☰</button>
      </div>

      {showSwitcher && (
        <ViewSwitcher
          activeId={viewId}
          onSwitch={switchView}
          onClose={() => setShowSwitcher(false)}
        />
      )}
    </div>
  )
}
