// RyujinXVI: the port's own text (Portuguese first, English for every other
// launcher language), its emblem and its community links.
import { getLanguage } from '../i18n'
import { esc } from '../ui'

/** Portuguese when the launcher is in Portuguese, English otherwise. */
export function rx(pt: string, en: string, ...args: (string | number)[]): string {
  let text = getLanguage() === 'pt-BR' ? pt : en
  args.forEach((arg, i) => { text = text.replaceAll(`{${i}}`, String(arg)) })
  return text
}

/** HTML-escaped [rx]. */
export function rxh(pt: string, en: string, ...args: (string | number)[]): string {
  return esc(rx(pt, en, ...args))
}

export function emPortugues(): boolean {
  return getLanguage() === 'pt-BR'
}

/** The emblem: the sea dragon Ryūjin coiled around the waves, XVI at its heart. */
export function logoSvg(size = 40): string {
  return `<svg class="rx-logo" width="${size}" height="${size}" viewBox="0 0 256 256" aria-hidden="true" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <radialGradient id="rxbg" cx="50%" cy="38%" r="70%"><stop offset="0" stop-color="#123a33"/><stop offset="0.55" stop-color="#0a1817"/><stop offset="1" stop-color="#050a0a"/></radialGradient>
    <linearGradient id="rxjade" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#7ef2cf"/><stop offset="0.45" stop-color="#2fd6a3"/><stop offset="1" stop-color="#0f7c5e"/></linearGradient>
    <linearGradient id="rxgold" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe08a"/><stop offset="1" stop-color="#d8962a"/></linearGradient>
  </defs>
  <rect x="8" y="8" width="240" height="240" rx="56" fill="url(#rxbg)"/>
  <rect x="8.5" y="8.5" width="239" height="239" rx="55.5" fill="none" stroke="#2fd6a3" stroke-opacity="0.28"/>
  <path d="M176 64 A78 78 0 1 0 204 120" fill="none" stroke="url(#rxjade)" stroke-width="22" stroke-linecap="round"/>
  <g fill="none" stroke="#062019" stroke-width="3" stroke-linecap="round" opacity="0.55"><path d="M122 54 q6 8 0 16"/><path d="M92 62 q8 6 4 15"/><path d="M68 82 q9 3 7 13"/><path d="M55 110 q9 0 9 10"/><path d="M56 140 q8 -3 11 6"/><path d="M68 168 q7 -5 12 3"/><path d="M90 190 q5 -7 12 -1"/><path d="M120 202 q2 -8 11 -5"/><path d="M150 200 q0 -8 9 -8"/><path d="M178 186 q-3 -7 5 -11"/><path d="M196 160 q-5 -5 1 -12"/></g>
  <path d="M164 46 L214 58 L196 74 L222 92 L186 88 Z" fill="url(#rxjade)"/>
  <path d="M170 50 L150 26 L182 52 Z" fill="url(#rxgold)"/>
  <path d="M184 56 L176 30 L196 58 Z" fill="url(#rxgold)" opacity="0.85"/>
  <circle cx="192" cy="66" r="4.5" fill="#ffe08a"/>
  <path d="M88 136 q14 -16 28 0 t28 0 t28 0" fill="none" stroke="url(#rxgold)" stroke-width="8" stroke-linecap="round"/>
  <path d="M98 160 q12 -12 24 0 t24 0 t24 0" fill="none" stroke="#2fd6a3" stroke-width="6" stroke-linecap="round" opacity="0.8"/>
  <text x="128" y="118" text-anchor="middle" font-family="Archivo, 'Segoe UI', Arial, sans-serif" font-weight="800" font-size="34" letter-spacing="3" fill="#ecf5f2">XVI</text>
</svg>`
}

/** A plain chat-bubble glyph for the community link (no third-party logo). */
export const chatIcon = `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M4 5.5A2.5 2.5 0 0 1 6.5 3h11A2.5 2.5 0 0 1 20 5.5v8a2.5 2.5 0 0 1-2.5 2.5H10l-4.2 3.6c-.5.4-1.3.1-1.3-.6V16A2.5 2.5 0 0 1 4 13.5v-8Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><circle cx="9" cy="9.6" r="1.2" fill="currentColor"/><circle cx="15" cy="9.6" r="1.2" fill="currentColor"/></svg>`

/** A code-branch glyph for the source repository. */
export const codeIcon = `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M8 7 3 12l5 5M16 7l5 5-5 5M14 4l-4 16" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>`

/** The navigation icon: a small coil. */
export const navIcon = `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M16.5 5.5A8 8 0 1 0 19.5 11" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="M15 3.5l5 1.2-1.8 1.6 2.6 1.8-3.6-.4z" fill="currentColor"/><path d="M8 13c1.3-1.4 2.7-1.4 4 0s2.7 1.4 4 0" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>`
