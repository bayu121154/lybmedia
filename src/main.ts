import { mount } from 'svelte'
import '@fontsource-variable/inter'
import './styles/app.css'
import './styles/theme.css'
import App from './App.svelte'
import { initTheme } from './app/theme'
import { initPrefs } from './app/prefs'

initTheme()
initPrefs()

export default mount(App, { target: document.getElementById('app')! })
