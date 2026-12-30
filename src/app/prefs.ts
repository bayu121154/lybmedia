import { invoke, isTauri } from '@tauri-apps/api/core'

export const accents = [
  { label: 'Ikuti tema', value: '' },
  { label: 'Ungu', value: '#8B5CF6' },
  { label: 'Cyan', value: '#0891B2' },
  { label: 'Hijau', value: '#15803D' },
  { label: 'Oranye', value: '#C2410C' },
  { label: 'Pink', value: '#DB2777' },
]

export interface Prefs {
  accent: string
  glass: 'off' | 'soft' | 'strong'
  motion: 'on' | 'off'
  closeToTray: boolean
}

const KEY = 'lybmedia.prefs'
const defaults: Prefs = { accent: '', glass: 'soft', motion: 'on', closeToTray: false }
let current: Prefs = { ...defaults }

function apply() {
  const root = document.documentElement
  if (current.accent) root.style.setProperty('--accent-primary', current.accent)
  else root.style.removeProperty('--accent-primary')
  root.dataset.glass = current.glass
  root.dataset.motion = current.motion
  if (isTauri()) {
    invoke('set_close_to_tray', { enabled: current.closeToTray }).catch((e) => console.warn(e))
  }
}

export function getPrefs(): Prefs {
  return { ...current }
}

export function setPrefs(change: Partial<Prefs>) {
  current = { ...current, ...change }
  apply()
  try {
    localStorage.setItem(KEY, JSON.stringify(current))
  } catch {
    console.warn('Preferences could not be saved')
  }
}

export function initPrefs() {
  try {
    current = { ...defaults, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') }
  } catch {
    current = { ...defaults }
  }
  apply()
}
