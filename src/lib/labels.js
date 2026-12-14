import { lang, pct, t } from './i18n.js';

// Names for the numeric codes the protocol uses.
export const ANC_MODES = [
  { id: 1, label: t('Gürültü Engelleme'), short: t('Engelle'), icon: 'cancel', blurb: t('Çevrendeki sesleri bastırır.') },
  { id: 2, label: t('Farkındalık'), short: t('Farkında'), icon: 'aware', blurb: t('Çevreni duymanı sağlar.') },
  { id: 0, label: t('Kapalı'), short: t('Kapalı'), icon: 'off', blurb: t('Mikrofonlarla işlem yapılmaz.') },
];

export const ANC_LEVELS = [
  { id: 1, label: t('Rahat') },
  { id: 0, label: t('Standart') },
  { id: 2, label: t('Ultra') },
  { id: 3, label: t('Dinamik') },
];

export const TAP_ACTIONS = { '-1': t('Yok'), 0: t('Sesli asistan'), 1: t('Oynat / Duraklat'), 2: t('Sonraki parça'), 7: t('Önceki parça') };
export const CALL_ACTIONS = { '-1': t('Yok'), 0: t('Aramayı yanıtla / bitir') };
export const PRESS_ACTIONS = { '-1': t('Yok'), 0: t('Sesli asistan'), 10: t('Gürültü kontrolünü değiştir') };
export const CYCLES = {
  1: t('Engelleme ↔ Kapalı'),
  2: t('Engelleme, Kapalı, Farkındalık'),
  3: t('Engelleme ↔ Farkındalık'),
  4: t('Farkındalık ↔ Kapalı'),
};
export const SWIPE_ACTIONS = { '-1': t('Yok'), 0: t('Ses seviyesi') };

const PRESET_NAMES = {
  default: t('Varsayılan'),
  bass: t('Bas güçlü'),
  treble: t('Tiz güçlü'),
  voices: t('Vokal'),
  symphony: t('Senfoni'),
  movie: t('Film'),
  podcast: t('Podcast'),
  game: t('Oyun'),
  sport: t('Spor'),
};
/** The firmware presets of the connected model. */
export const presetsFor = (profile) => (profile?.eq_presets ?? []).map(([id, kind]) => ({ id, label: PRESET_NAMES[kind] }));
export const EQ_FREQUENCIES = ['31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];

const NAMES = new Intl.DisplayNames([lang], { type: 'language' });
export const languageName = (code) => {
  try {
    return NAMES.of(code) ?? code;
  } catch {
    return code;
  }
};

export const eqName = (eq, profile) => {
  if (!eq) return null;
  const preset = presetsFor(profile).find((p) => p.id === eq.current);
  return preset?.label ?? eq.custom.find((c) => c.id === eq.current)?.name ?? t('Bilinmeyen');
};

export const percent = (cell) => (cell?.level == null ? '—' : pct(cell.level));
