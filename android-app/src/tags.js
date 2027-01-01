// Membaca judul, artis, dan cover dari tag ID3 di file MP3
const decode = (bytes, enc) => {
  const label = enc === 0 ? 'windows-1252' : enc === 3 ? 'utf-8' : enc === 2 || bytes[0] === 0xfe ? 'utf-16be' : 'utf-16le'
  return new TextDecoder(label).decode(bytes).replace(/\0+$/, '')
}
const safe = (b) => (b[0] << 21) | (b[1] << 14) | (b[2] << 7) | b[3]
const plain = (b) => ((b[0] << 24) | (b[1] << 16) | (b[2] << 8) | b[3]) >>> 0

export async function readTags(file) {
  const out = { title: '', artist: '', cover: '' }
  const head = new Uint8Array(await file.slice(0, 10).arrayBuffer())
  if (String.fromCharCode(...head.slice(0, 3)) !== 'ID3' || head[3] < 3) return out
  const data = new Uint8Array(await file.slice(10, 10 + safe(head.slice(6))).arrayBuffer())
  const size = head[3] === 4 ? safe : plain
  let i = head[5] & 0x40 ? size(data) + (head[3] === 3 ? 4 : 0) : 0
  while (i + 10 <= data.length) {
    const id = String.fromCharCode(...data.slice(i, i + 4))
    const length = size(data.slice(i + 4, i + 8))
    if (!length || id[0] === '\0') break
    const body = data.subarray(i + 10, i + 10 + length)
    if (id === 'TIT2') out.title = decode(body.subarray(1), body[0])
    if (id === 'TPE1') out.artist = decode(body.subarray(1), body[0])
    if (id === 'APIC' && !out.cover) {
      const enc = body[0]
      let p = body.indexOf(0, 1)
      const mime = decode(body.subarray(1, p), 0) || 'image/jpeg'
      p += 2
      if (enc === 1 || enc === 2) {
        while (p + 1 < body.length && (body[p] || body[p + 1])) p += 2
        p += 2
      } else {
        while (p < body.length && body[p]) p++
        p += 1
      }
      out.cover = URL.createObjectURL(new Blob([body.slice(p)], { type: mime }))
    }
    i += 10 + length
  }
  return out
}
