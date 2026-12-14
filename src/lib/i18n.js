// Turkish text is the key; `locales/strings.json` holds [en, de, fr, es] for each.
// The Rust side reads the same file.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import strings from '../locales/strings.json';

export const LANGUAGES = [
  { id: 'tr', label: 'Türkçe' },
  { id: 'en', label: 'English' },
  { id: 'de', label: 'Deutsch' },
  { id: 'fr', label: 'Français' },
  { id: 'es', label: 'Español' },
];
const COLUMNS = ['en', 'de', 'fr', 'es'];
const STORE = 'ui-language';

export const choice = localStorage.getItem(STORE) ?? 'system';
const system = navigator.language.slice(0, 2);
export const lang = LANGUAGES.some((l) => l.id === choice) ? choice
  : LANGUAGES.some((l) => l.id === system) ? system : 'en';

export function t(key, values = {}) {
  const text = lang === 'tr' ? key : strings[key]?.[COLUMNS.indexOf(lang)] ?? key;
  return text.replace(/\{(\w+)\}/g, (match, name) => values[name] ?? match);
}

/** "%50" in Turkish, "50 %" or "50%" elsewhere. */
export const pct = (value) => new Intl.NumberFormat(lang, { style: 'percent' }).format(value / 100);

/** Every label is read once at start-up, so a change reloads the windows. */
export function setLanguage(next) {
  localStorage.setItem(STORE, next);
  window.location.reload();
}

export function startLanguage() {
  document.documentElement.lang = lang; // Upper-casing "i" depends on it.
  invoke('set_language', { code: lang }).catch(() => {});
  listen('language', ({ payload }) => payload !== lang && window.location.reload()).catch(() => {});
}
