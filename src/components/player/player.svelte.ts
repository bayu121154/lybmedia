import { invoke, isTauri } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'

export type Status = {
  state: string; title: string | null; position: number; duration: number
  queue_pos: number; queue_len: number; has_prev: boolean; has_next: boolean
  shuffle: boolean; repeat: 'Off' | 'One' | 'All'
  speed: number; muted: boolean
}

const desktop = isTauri()

export const player = $state({
  status: {
    state: 'Idle', title: null, position: 0, duration: 0,
    queue_pos: 0, queue_len: 0, has_prev: false, has_next: false, shuffle: false, repeat: 'Off', speed: 1, muted: false,
  } as Status,
  error: '',
  drag: null as number | null,
  volume: Number(localStorage.getItem('lybmedia.volume') ?? 80),
})

export const time = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`

let volumeSent = false

async function refresh() {
  player.status = await invoke<Status>('player_status')
  if (!volumeSent && player.status.state !== 'Idle') {
    volumeSent = true
    await invoke('player_volume', { volume: player.volume })
  }
}

export async function run(command: string, args?: Record<string, unknown>) {
  try {
    player.error = ''
    await invoke(command, args)
    await refresh()
  } catch (e) {
    player.error = String(e)
  }
}

export async function pick(command: 'player_open' | 'player_add') {
  await run(command)
  if (!player.error) await run('player_volume', { volume: player.volume })
}

export async function seek(seconds: number) {
  await run('player_seek', { seconds })
  player.drag = null
}

export function setVolume(value: number) {
  player.volume = value
  localStorage.setItem('lybmedia.volume', String(value))
  run('player_volume', { volume: value })
}

// Dipanggil sekali: cek status berkala dan terima drag-drop
export function startPlayer() {
  if (!desktop) return
  const timer = setInterval(() => refresh().catch((e) => (player.error = String(e))), 500)
  const unlisten = getCurrentWebview().onDragDropEvent(async ({ payload }) => {
    if (payload.type !== 'drop') return
    await run('player_drop', { paths: payload.paths })
    if (!player.error) await run('player_volume', { volume: player.volume })
  })
  return () => {
    clearInterval(timer)
    unlisten.then((stop) => stop())
  }
}

export function playerKey(e: KeyboardEvent) {
  if (!desktop || e.altKey || e.metaKey) return
  const target = e.target as HTMLElement
  if (target.matches('input:not([type=range]), textarea, select')) return
  const slider = target.matches('input[type=range]')
  let action: (() => void) | undefined
  if (e.code === 'Space' && !e.ctrlKey) action = () => { if (!e.repeat) run('player_toggle') }
  else if (!e.ctrlKey && e.code === 'KeyM') action = () => { if (!e.repeat) run('player_mute') }
  else if (e.ctrlKey && e.code === 'KeyO') action = () => pick('player_open')
  else if (e.ctrlKey && e.code === 'ArrowRight') action = () => run('player_next')
  else if (e.ctrlKey && e.code === 'ArrowLeft') action = () => run('player_prev')
  else if (e.ctrlKey && e.code === 'ArrowUp') action = () => setVolume(Math.min(100, player.volume + 5))
  else if (e.ctrlKey && e.code === 'ArrowDown') action = () => setVolume(Math.max(0, player.volume - 5))
  else if (!slider && e.code === 'ArrowRight') action = () => seek(player.status.position + 5)
  else if (!slider && e.code === 'ArrowLeft') action = () => seek(Math.max(0, player.status.position - 5))
  if (!action) return
  e.preventDefault()
  action()
}

export function wheelVolume(node: HTMLInputElement) {
  const onwheel = (e: WheelEvent) => {
    if (node.disabled || e.deltaY === 0) return
    e.preventDefault()
    const min = Number(node.min || 0)
    const max = Number(node.max || 100)
    const next = Number(node.value) - Math.sign(e.deltaY) * (max - min) / 20
    node.value = String(Math.min(max, Math.max(min, next)))
    node.dispatchEvent(new Event('input', { bubbles: true }))
    node.dispatchEvent(new Event('change', { bubbles: true }))
  }
  node.addEventListener('wheel', onwheel, { passive: false })
  return { destroy: () => node.removeEventListener('wheel', onwheel) }
}
