export type BrandIcon = 'github' | 'instagram' | 'threads' | 'telegram' | 'donate'

export interface ExternalLink {
  label: string
  icon: BrandIcon
  url: string
}

export const socialLinks: ExternalLink[] = [
  { label: 'GitHub', icon: 'github', url: 'https://github.com/bayu121154' },
  { label: 'Instagram', icon: 'instagram', url: 'https://www.instagram.com/lybtech_121154/' },
  { label: 'Threads', icon: 'threads', url: 'https://www.threads.com/@lybtech_121154' },
  { label: 'Telegram', icon: 'telegram', url: 'https://t.me/+N9FBVX4t1pwwZGE1' },
]

export const supportConfig = {
  imagePath: '/saweria.jpg',
  links: [
    { label: 'Saweria', icon: 'donate' as BrandIcon, url: 'https://saweria.co/LybTech121154' },
  ],
}
