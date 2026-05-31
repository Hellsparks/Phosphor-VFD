import { useEffect, useRef, useState } from 'react'

interface ModuleEntry { id: string; name: string; author: string; version: string }

interface Props {
  activeId: string | null
  onSwitch: (id: string) => void
  onClose: () => void
}

export default function ViewSwitcher({ activeId, onSwitch, onClose }: Props) {
  const [modules, setModules] = useState<ModuleEntry[]>([])
  const [uploading, setUploading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const fileRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    fetch('/api/modules')
      .then((r) => r.json())
      .then(setModules)
      .catch(() => {})
  }, [])

  async function handleImport(file: File) {
    setError(null)
    setUploading(true)
    try {
      const fd = new FormData()
      fd.append('schelm', file)
      const res = await fetch('/api/modules', { method: 'POST', body: fd })
      const data = await res.json() as { id?: string; error?: string }
      if (!res.ok) { setError(data.error ?? 'Import failed'); return }
      // Refresh list and switch to imported module
      const list = await fetch('/api/modules').then((r) => r.json()) as ModuleEntry[]
      setModules(list)
      if (data.id) onSwitch(data.id)
    } catch (e) {
      setError(String(e))
    } finally {
      setUploading(false)
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex" onClick={onClose}>
      {/* Backdrop */}
      <div className="absolute inset-0 bg-black/60" />

      {/* Drawer */}
      <div
        className="relative ml-auto w-72 h-full bg-[#13141c] border-l border-slate-700 flex flex-col shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between p-4 border-b border-slate-700">
          <span className="text-slate-200 font-semibold text-sm">Modules</span>
          <button onClick={onClose} className="text-slate-400 hover:text-white text-lg leading-none">✕</button>
        </div>

        <div className="flex-1 overflow-y-auto p-2 space-y-1">
          {modules.map((m) => (
            <button
              key={m.id}
              onClick={() => { onSwitch(m.id); onClose() }}
              className={`w-full text-left px-3 py-2 rounded-lg text-sm transition-colors ${
                m.id === activeId
                  ? 'bg-cyan-700 text-white'
                  : 'text-slate-300 hover:bg-slate-700'
              }`}
            >
              <div className="font-medium">{m.name}</div>
              <div className="text-xs text-slate-400">{m.author} · v{m.version}</div>
            </button>
          ))}
          {modules.length === 0 && (
            <p className="text-slate-500 text-xs px-3 py-2">No modules yet.</p>
          )}
        </div>

        <div className="p-3 border-t border-slate-700">
          {error && <p className="text-red-400 text-xs mb-2">{error}</p>}
          <button
            onClick={() => fileRef.current?.click()}
            disabled={uploading}
            className="w-full py-2 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 text-sm disabled:opacity-50"
          >
            {uploading ? 'Importing…' : '+ Import .schelm'}
          </button>
          <input
            ref={fileRef}
            type="file"
            accept=".schelm,.zip"
            className="hidden"
            onChange={(e) => { const f = e.target.files?.[0]; if (f) handleImport(f) }}
          />
        </div>
      </div>
    </div>
  )
}
