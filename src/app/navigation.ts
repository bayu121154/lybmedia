import { RefreshCw } from '@lucide/svelte'
import {
  House, Disc3, Search, Music, Album, Users, Film, Folder,
  Heart, ListMusic, History, TrendingUp, SlidersHorizontal,
  AudioWaveform, MicVocal, Settings, HeartHandshake, Info
} from '@lucide/svelte'

export interface NavItem { label: string; icon: typeof House }
export interface NavGroup { title: string; items: NavItem[] }

export const navigation: NavGroup[] = [
  { title: 'Main', items: [
    { label: 'Home', icon: House }, { label: 'Now Playing', icon: Disc3 }, { label: 'Search', icon: Search } ] },
  { title: 'Library', items: [
    { label: 'All Music', icon: Music }, { label: 'Albums', icon: Album }, { label: 'Artists', icon: Users },
    { label: 'Videos', icon: Film }, { label: 'Folders', icon: Folder } ] },
  { title: 'Collection', items: [
    { label: 'Favorites', icon: Heart }, { label: 'Playlists', icon: ListMusic },
    { label: 'Recently Played', icon: History }, { label: 'Most Played', icon: TrendingUp } ] },
  { title: 'Studio', items: [
    { label: 'Audio Lab', icon: SlidersHorizontal }, { label: 'Visualizer', icon: AudioWaveform },
    { label: 'Lyrics Studio', icon: MicVocal } ] },
  { title: 'App', items: [
    { label: 'Settings', icon: Settings }, { label: 'Support', icon: HeartHandshake }, { label: 'Updates', icon: RefreshCw }, { label: 'About', icon: Info } ] },
]
