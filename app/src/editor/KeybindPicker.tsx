import { useEffect, useState } from 'react'
import type { SchelmBinding } from '../types/schelm'

interface IndexEntry {
  scAction: string
  label: string
  category: string
  boundKey: string
}

interface Props {
  binding: SchelmBinding
  onSave: (binding: SchelmBinding) => void
  onClose: () => void
}

export default function KeybindPicker({ binding, onSave, onClose }: Props) {
  const [entries, setEntries] = useState<IndexEntry[]>([])
  const [query, setQuery] = useState('')
  const [category, setCategory] = useState('')
  const [categories, setCategories] = useState<string[]>([])
  const [selected, setSelected] = useState<IndexEntry | null>(null)
  const [rawKey, setRawKey] = useState(binding.fallbackKeys?.join('+') ?? '')
  const [activation, setActivation] = useState(binding.activation ?? 'tap')
  const [tab, setTab] = useState<'search' | 'raw'>('search')

  useEffect(() => {
    fetch('/api/keybinds/categories').then((r) => r.json()).then(setCategories).catch(() => {})
  }, [])

  useEffect(() => {
    const params = new URLSearchParams()
    if (query) params.set('q', query)
    if (category) params.set('category', category)
    fetch(`/api/keybinds?${params}`).then((r) => r.json()).then(setEntries).catch(() => {})
  }, [query, category])

  function save() {
    if (tab === 'search' && selected) {
      onSave({
        scAction: selected.scAction,
        fallbackKeys: selected.boundKey ? [selected.boundKey] : [],
        activation,
      })
    } else {
      const keys = rawKey.split('+').map((k) => k.trim()).filter(Boolean)
      onSave({ ...binding, fallbackKeys: keys, activation })
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center" onClick={onClose}>
      <div className="absolute inset-0 bg-black/70" />
      <div
        className="relative bg-[#13141c] border border-slate-700 rounded-xl w-[480px] max-h-[80vh] flex flex-col shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-4 py-3 border-b border-slate-700">
          <span className="text-slate-200 font-semibold text-sm">Keybind</span>
          <button onClick={onClose} className="text-slate-400 hover:text-white">✕</button>
        </div>

        {/* Tabs */}
        <div className="flex border-b border-slate-700">
          {(['search', 'raw'] as const).map((t) => (
            <button key={t} onClick={() => setTab(t)}
              className={`px-4 py-2 text-sm ${tab === t ? 'text-cyan-400 border-b-2 border-cyan-400' : 'text-slate-400'}`}>
              {t === 'search' ? 'SC Action' : 'Raw Key'}
            </button>
          ))}
        </div>

        {tab === 'search' ? (
          <>
            <div className="flex gap-2 p-3">
              <input
                autoFocus
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Search actions…"
                className="flex-1 bg-slate-800 border border-slate-600 rounded-lg px-3 py-1.5 text-sm text-white placeholder-slate-500 outline-none focus:border-cyan-500"
              />
              <select
                value={category}
                onChange={(e) => setCategory(e.target.value)}
                className="bg-slate-800 border border-slate-600 rounded-lg px-2 py-1.5 text-sm text-slate-300 outline-none"
              >
                <option value="">All</option>
                {categories.map((c) => <option key={c}>{c}</option>)}
              </select>
            </div>

            <div className="flex-1 overflow-y-auto px-3 pb-3 space-y-0.5">
              {entries.map((e) => (
                <div
                  key={e.scAction}
                  onClick={() => setSelected(e)}
                  className={`flex items-center justify-between px-3 py-2 rounded-lg cursor-pointer text-sm ${
                    selected?.scAction === e.scAction
                      ? 'bg-cyan-700 text-white'
                      : 'text-slate-300 hover:bg-slate-700'
                  }`}
                >
                  <div>
                    <span className="font-medium">{e.label}</span>
                    <span className="ml-2 text-xs text-slate-500">{e.category}</span>
                  </div>
                  <span className="text-xs font-mono text-cyan-400">{e.boundKey || '—'}</span>
                </div>
              ))}
            </div>
          </>
        ) : (
          <div className="p-4">
            <label className="text-slate-400 text-xs block mb-1">Key(s) — separate modifiers with +</label>
            <input
              autoFocus
              value={rawKey}
              onChange={(e) => setRawKey(e.target.value)}
              placeholder="e.g. lalt+n or f5"
              className="w-full bg-slate-800 border border-slate-600 rounded-lg px-3 py-1.5 text-sm text-white font-mono placeholder-slate-500 outline-none focus:border-cyan-500"
            />
            <p className="text-slate-500 text-xs mt-2">
              Modifiers: shift, lshift, rshift, ctrl, lctrl, rctrl, alt, lalt, ralt
            </p>
          </div>
        )}

        {/* Activation + Save */}
        <div className="flex items-center gap-3 p-3 border-t border-slate-700">
          <label className="text-slate-400 text-xs">Activation</label>
          <select
            value={activation}
            onChange={(e) => setActivation(e.target.value as typeof activation)}
            className="bg-slate-800 border border-slate-600 rounded px-2 py-1 text-xs text-slate-300 outline-none"
          >
            <option value="tap">tap</option>
            <option value="hold">hold</option>
            <option value="combo">combo</option>
          </select>
          <button
            onClick={save}
            disabled={tab === 'search' ? !selected : !rawKey.trim()}
            className="ml-auto px-4 py-1.5 rounded-lg bg-cyan-600 hover:bg-cyan-500 text-white text-sm disabled:opacity-40"
          >
            Apply
          </button>
        </div>
      </div>
    </div>
  )
}
