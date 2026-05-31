import { useState } from 'react'
import type { SchelmItem } from '../types/schelm'
import KeybindPicker from './KeybindPicker'

interface Props {
  item: SchelmItem
  onUpdate: (patch: Partial<SchelmItem>) => void
  onDelete: () => void
}

export default function PropertiesPanel({ item, onUpdate, onDelete }: Props) {
  const [showPicker, setShowPicker] = useState(false)

  return (
    <div className="h-full overflow-y-auto p-3 space-y-3 text-sm">
      <div className="flex items-center justify-between">
        <span className="text-slate-300 font-semibold capitalize">{item.type}</span>
        <button onClick={onDelete} className="text-red-400 hover:text-red-300 text-xs">Delete</button>
      </div>

      {/* Label / text */}
      {(item.type !== 'image') && (
        <Field label={item.type === 'label' ? 'Text' : 'Label'}>
          <input
            value={(item.type === 'label' ? item.text : item.label) ?? ''}
            onChange={(e) => onUpdate(item.type === 'label' ? { text: e.target.value } : { label: e.target.value })}
            className="w-full bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white outline-none focus:border-cyan-500"
          />
        </Field>
      )}

      {/* Size */}
      <Field label="Size (w × h)">
        <div className="flex gap-2">
          <input type="number" value={item.rect.w}
            onChange={(e) => onUpdate({ rect: { ...item.rect, w: +e.target.value } })}
            className="w-16 bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white text-xs outline-none" />
          <span className="text-slate-500">×</span>
          <input type="number" value={item.rect.h}
            onChange={(e) => onUpdate({ rect: { ...item.rect, h: +e.target.value } })}
            className="w-16 bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white text-xs outline-none" />
        </div>
      </Field>

      {/* Position */}
      <Field label="Position (x, y)">
        <div className="flex gap-2">
          <input type="number" value={item.rect.x}
            onChange={(e) => onUpdate({ rect: { ...item.rect, x: +e.target.value } })}
            className="w-16 bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white text-xs outline-none" />
          <input type="number" value={item.rect.y}
            onChange={(e) => onUpdate({ rect: { ...item.rect, y: +e.target.value } })}
            className="w-16 bg-slate-800 border border-slate-600 rounded px-2 py-1 text-white text-xs outline-none" />
        </div>
      </Field>

      {/* Binding */}
      {item.binding && (
        <div>
          <div className="text-slate-400 text-xs mb-1">Binding</div>
          <div className="bg-slate-800 rounded p-2 text-xs space-y-1">
            {item.binding.scAction && (
              <div><span className="text-slate-500">action: </span><span className="text-cyan-400 font-mono">{item.binding.scAction}</span></div>
            )}
            {item.binding.fallbackKeys?.length ? (
              <div><span className="text-slate-500">keys: </span><span className="text-yellow-400 font-mono">{item.binding.fallbackKeys.join('+')}</span></div>
            ) : (
              <div className="text-red-400">No keys — assign one</div>
            )}
            {item.binding.activation && (
              <div><span className="text-slate-500">activation: </span><span className="text-slate-300">{item.binding.activation}</span></div>
            )}
          </div>
          <button
            onClick={() => setShowPicker(true)}
            className="mt-1 w-full py-1 rounded bg-slate-700 hover:bg-slate-600 text-slate-300 text-xs"
          >
            Change keybind…
          </button>
        </div>
      )}

      {showPicker && item.binding && (
        <KeybindPicker
          binding={item.binding}
          onSave={(b) => { onUpdate({ binding: b }); setShowPicker(false) }}
          onClose={() => setShowPicker(false)}
        />
      )}
    </div>
  )
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div>
      <label className="text-slate-400 text-xs block mb-1">{label}</label>
      {children}
    </div>
  )
}
