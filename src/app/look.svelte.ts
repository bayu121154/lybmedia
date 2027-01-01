export const look = $state({
  name: location.search.includes('retro') ? 'kartu' : localStorage.getItem('lybmedia.look') ?? 'modern',
})

export function setLook(name: 'modern' | 'kartu') {
  look.name = name
  localStorage.setItem('lybmedia.look', name)
}
