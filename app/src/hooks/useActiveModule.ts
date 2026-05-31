import { useEffect, useState, useRef } from 'react'
import type { SchelmModule } from '../types/schelm'

interface State {
  module: SchelmModule | null
  viewId: string | null
}

export function useActiveModule(): State {
  const [state, setState] = useState<State>({ module: null, viewId: null })
  const currentId = useRef<string | null>(null)

  useEffect(() => {
    let cancelled = false

    async function poll() {
      if (cancelled) return
      try {
        const viewRes = await fetch('/api/active-view')
        if (!viewRes.ok) throw new Error('active-view failed')
        const { id } = (await viewRes.json()) as { id: string | null }

        if (id && id !== currentId.current) {
          const modRes = await fetch(`/api/modules/${id}`)
          if (modRes.ok) {
            const mod = (await modRes.json()) as SchelmModule
            if (!cancelled) {
              currentId.current = id
              setState({ module: mod, viewId: id })
            }
          }
        }
      } catch {
        // network hiccup — retry on next poll
      }
      if (!cancelled) setTimeout(poll, 2000)
    }

    poll()
    return () => { cancelled = true }
  }, [])

  return state
}
