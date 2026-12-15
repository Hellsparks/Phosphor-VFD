import type { ClientMsg, ServerMsg } from './types'

export type LinkState = 'connecting' | 'pending' | 'linked' | 'lost' | 'denied'

/**
 * One WebSocket to the host with automatic reconnect and a latency probe.
 * Messages sent while disconnected are dropped on purpose: replaying stale
 * button presses after a reconnect would be worse than losing them.
 */
export class Link {
  state: LinkState = 'connecting'
  rttMs = 0
  /** Why the host refused us, when state is 'denied'. */
  reason = ''
  /** Short id the host shows while this device waits for approval. */
  pendingId = ''
  private ws?: WebSocket
  private retry = 0
  private pingN = 0
  private pingSent = new Map<number, number>()
  private timer?: number

  constructor(
    private key: string,
    private device: string,
    private token: string,
    private onMessage: (m: ServerMsg) => void,
    private onState: (s: LinkState) => void,
  ) {}

  connect() {
    const proto = location.protocol === 'https:' ? 'wss' : 'ws'
    const ws = new WebSocket(`${proto}://${location.host}/ws`)
    this.ws = ws
    this.set('connecting')
    ws.onopen = () => ws.send(JSON.stringify({ t: 'hello', key: this.key, device: this.device, token: this.token }))
    ws.onmessage = (ev) => {
      const m = JSON.parse(ev.data) as ServerMsg
      if (m.t === 'welcome') {
        this.retry = 0
        this.set('linked')
        this.startPing()
      } else if (m.t === 'pending') {
        this.pendingId = m.id
        this.set('pending')
        return
      } else if (m.t === 'error' && ['bad key', 'denied', 'update panel'].includes(m.msg)) {
        this.reason = m.msg
        this.set('denied')
        return
      } else if (m.t === 'pong') {
        const sent = this.pingSent.get(m.n)
        if (sent !== undefined) {
          this.rttMs = performance.now() - sent
          this.pingSent.delete(m.n)
          this.onState(this.state)
        }
        return
      }
      this.onMessage(m)
    }
    ws.onclose = () => {
      window.clearInterval(this.timer)
      if (this.state === 'denied') return
      this.set('lost')
      const delay = Math.min(5000, 250 * 2 ** this.retry++)
      window.setTimeout(() => this.connect(), delay)
    }
  }

  send(m: ClientMsg) {
    if (this.ws?.readyState === WebSocket.OPEN && this.state === 'linked') {
      this.ws.send(JSON.stringify(m))
    }
  }

  private startPing() {
    window.clearInterval(this.timer)
    const ping = () => {
      const n = ++this.pingN
      this.pingSent.set(n, performance.now())
      if (this.pingSent.size > 10) this.pingSent.delete(this.pingSent.keys().next().value!)
      this.ws?.send(JSON.stringify({ t: 'ping', n }))
    }
    ping()
    this.timer = window.setInterval(ping, 2000)
  }

  private set(s: LinkState) {
    this.state = s
    this.onState(s)
  }
}
