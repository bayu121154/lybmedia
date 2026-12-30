export const themes = [
  { id: 'dark', label: 'Dark Glass', preview: 'linear-gradient(135deg, #0B0D12 50%, #8B5CF6)' },
  { id: 'red', label: 'LYB Red', preview: 'linear-gradient(135deg, #0C0809 45%, #E11D2E, #FF6B6B)' },
  { id: 'midnight', label: 'Midnight (AMOLED)', preview: 'linear-gradient(135deg, #000 70%, #6D4AE0)' },
  { id: 'ocean', label: 'Ocean', preview: 'linear-gradient(135deg, #06121F 40%, #22D3EE)' },
  { id: 'sunset', label: 'Sunset', preview: 'linear-gradient(135deg, #160D12 35%, #FB923C, #EC4899)' },
  { id: 'light', label: 'Light Glass', preview: 'linear-gradient(135deg, #F4F6FB 50%, #A78BFA)' },
  { id: 'system', label: 'Ikuti Windows', preview: 'linear-gradient(135deg, #F4F6FB 50%, #0B0D12 50%)' },
] as const

export type ThemeId = (typeof themes)[number]['id']

const KEY = 'lybmedia.theme'
const lightQuery = window.matchMedia('(prefers-color-scheme: light)')
let current: ThemeId = 'dark'

function apply() {
  const resolved = current === 'system' ? (lightQuery.matches ? 'light' : 'dark') : current
  document.documentElement.dataset.theme = resolved
}

export function getTheme(): ThemeId {
  return current
}

export function setTheme(id: ThemeId) {
  current = id
  apply()
  try {
    localStorage.setItem(KEY, id)
  } catch {
    console.warn('Theme could not be saved')
  }
}

export function initTheme() {
  try {
    const saved = localStorage.getItem(KEY)
    current = themes.find((t) => t.id === saved)?.id ?? 'dark'
  } catch {
    current = 'dark'
  }
  apply()
  lightQuery.addEventListener('change', apply)
}
