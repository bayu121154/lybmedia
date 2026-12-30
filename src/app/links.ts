export type BrandIcon = 'github' | 'instagram' | 'threads' | 'telegram' | 'donate'

export interface ExternalLink {
  label: string
  icon: BrandIcon
  url: string
}

export const socialLinks: ExternalLink[] = [
  { label: 'GitHub', icon: 'github', url: '' },
  { label: 'Instagram', icon: 'instagram', url: '' },
  { label: 'Threads', icon: 'threads', url: '' },
  { label: 'Telegram', icon: 'telegram', url: '' },
]

export const supportConfig = {
  imagePath: '', // isi path gambar QR/banner donasi nanti
  links: [
    { label: 'Link Donasi', icon: 'donate' as BrandIcon, url: '' },
  ],
}
