import { mount } from 'svelte'
import '@fontsource-variable/inter'
import './styles/app.css'
import './styles/theme.css'
import App from './App.svelte'
import { initTheme } from './app/theme'

initTheme()

export default mount(App, { target: document.getElementById('app')! })
