// Entrada das telas do Eng HVAC (`hvac.html`, construído em `dist-hvac` com `pnpm build:hvac`).
import '@fontsource/ibm-plex-sans/latin-400.css';
import '@fontsource/ibm-plex-sans/latin-500.css';
import '@fontsource/ibm-plex-sans/latin-600.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '../app.css';
import './tema.css';
import { mount } from 'svelte';
import App from './App.svelte';

// Tema: o salvo; sem preferência, o escuro (programa de projeto, muitas horas de tela)
let salvo: string | null = null;
try {
  salvo = localStorage.getItem('eng-hvac-tema');
} catch {
  /* sem storage */
}
document.documentElement.classList.toggle('dark', salvo !== 'claro');

const app = mount(App, { target: document.getElementById('app')! });
document.getElementById('abertura')?.remove();
export default app;
