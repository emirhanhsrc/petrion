import { useEffect, useState } from 'react';
import { motion } from 'motion/react';
import { EQ_FREQUENCIES, presetsFor } from '../lib/labels.js';
import { isMac } from '../lib/platform.js';
import { t } from '../lib/i18n.js';

const LIMIT = 60; // tenths of a dB
const STORE = 'eq-presets';
const FLAT = Array(10).fill(0);
const GROUPS = [
  { label: t('Bas'), from: 0, to: 3 },
  { label: t('Orta'), from: 3, to: 7 },
  { label: t('Tiz'), from: 7, to: 10 },
];
const clamp = (v) => Math.max(-LIMIT, Math.min(LIMIT, v));
const db = (v) => `${v > 0 ? '+' : ''}${(v / 10).toFixed(1)}`;

function loadLocal() {
  try {
    const list = JSON.parse(localStorage.getItem(STORE));
    return Array.isArray(list) ? list.filter((p) => p?.name && p.bands?.length === 10) : [];
  } catch {
    return [];
  }
}

function Curve({ bands, muted }) {
  const points = bands.map((v, i) => [30 + i * 60, 70 - (v / LIMIT) * 58]);
  const line = points.reduce((path, [x, y], i) => {
    if (i === 0) return `M${x} ${y}`;
    const [px, py] = points[i - 1];
    return `${path}C${px + 30} ${py} ${x - 30} ${y} ${x} ${y}`;
  }, '');
  return (
    <svg className={muted ? 'curve muted' : 'curve'} viewBox="0 0 600 140" preserveAspectRatio="none" aria-hidden="true">
      <path d="M0 70H600" className="curve-zero" />
      <motion.path className="curve-area" initial={false} animate={{ d: `${line}L570 140L30 140Z` }} transition={{ duration: 0.25 }} />
      <motion.path className="curve-line" initial={false} animate={{ d: line }} transition={{ duration: 0.25 }} />
    </svg>
  );
}

export default function Equalizer({ device }) {
  const { data, busy, set } = device;
  const { current, custom } = data.eq;
  const active = custom.find((c) => c.id === current);
  const [draft, setDraft] = useState(null); // unsaved edits: { bands, name, id }
  const [local, setLocal] = useState(loadLocal);
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(local)), [local]);

  const view = draft ?? (active ? { bands: active.bands, name: active.name, id: active.id } : null);
  const bands = view?.bands ?? FLAT;
  const name = view?.name ?? '';

  const edit = (next) => setDraft({ name: name || t('Benim ayarım'), id: view?.id ?? null, bands: next });
  const setBand = (index, value) => edit(bands.map((b, i) => (i === index ? value : b)));
  const average = ({ from, to }) => Math.round(bands.slice(from, to).reduce((a, b) => a + b, 0) / (to - from));
  const shift = (group, value) => {
    const delta = value - average(group);
    edit(bands.map((b, i) => (i >= group.from && i < group.to ? clamp(b + delta) : b)));
  };

  const select = async (id) => {
    if (await set({ kind: 'eq_select', id })) setDraft(null);
  };
  const apply = async () => {
    const id = custom.some((c) => c.id === view.id) ? view.id : null;
    if (await set({ kind: 'eq_save', id, name, bands })) setDraft(null);
  };
  const saveLocal = () =>
    setLocal((list) => [...list.filter((p) => p.name !== name.trim()), { name: name.trim(), bands }]);

  return (
    <div className="stack">
      <div className="chips" role="group" aria-label={t('Kulaklıktaki ön ayarlar')}>
        {[...presetsFor(data.profile), ...custom.map((c) => ({ id: c.id, label: c.name }))].map((preset) => (
          <button key={preset.id} type="button" className="chip" aria-pressed={!draft && current === preset.id}
            disabled={busy} onClick={() => select(preset.id)}>
            {preset.label}
          </button>
        ))}
      </div>

      {data.profile.custom_eq && <>
      <section className="panel">
        <Curve bands={bands} muted={!view} />
        <div className="bands">
          {EQ_FREQUENCIES.map((frequency, i) => (
            <label key={frequency} className="band">
              <output>{db(bands[i])}</output>
              <input type="range" className="vertical" min={-LIMIT} max={LIMIT} step="5" value={bands[i]}
                aria-label={`${frequency} Hz`} aria-valuetext={`${db(bands[i])} dB`}
                onChange={(e) => setBand(i, Number(e.target.value))} />
              <span>{frequency}</span>
            </label>
          ))}
        </div>
        {!view && <p className="hint">{t('Bu ön ayarın eğrisi kulaklığın içinde saklı. Kendi ayarını yapmak için bir kaydırıcıyı oynat.')}</p>}
      </section>

      <section className="panel tone">
        {GROUPS.map((group) => (
          <label key={group.label}>
            <span>{group.label}</span>
            <input type="range" min={-LIMIT} max={LIMIT} step="5" value={average(group)}
              onChange={(e) => shift(group, Number(e.target.value))} />
            <output>{db(average(group))}</output>
          </label>
        ))}
      </section>

      </>}

      {view && (
        <div className="eq-actions">
          <input type="text" value={name} maxLength={23} aria-label={t('Ön ayar adı')}
            onChange={(e) => setDraft({ ...view, bands, name: e.target.value })} />
          <button type="button" className="primary" disabled={busy || !name.trim() || !draft} onClick={apply}>{t('Kulaklığa uygula')}</button>
          <button type="button" disabled={!name.trim()} onClick={saveLocal}>{isMac ? t('Bu Mac’e kaydet') : t('Bu bilgisayara kaydet')}</button>
          {draft && <button type="button" onClick={() => setDraft(null)}>{t('Geri al')}</button>}
          {active && !draft && (
            <button type="button" className="danger" disabled={busy} onClick={() => set({ kind: 'eq_delete', id: active.id })}>
              {t('Kulaklıktan sil')}
            </button>
          )}
        </div>
      )}

      {data.profile.custom_eq && local.length > 0 && (
        <div className="local">
          <h3>{isMac ? t('Bu Mac’te kayıtlı') : t('Bu bilgisayarda kayıtlı')}</h3>
          <div className="chips">
            {local.map((preset) => (
              <span key={preset.name} className="chip split">
                <button type="button" onClick={() => setDraft({ ...preset, id: custom.find((c) => c.name === preset.name)?.id ?? null })}>
                  {preset.name}
                </button>
                <button type="button" aria-label={t('{name} ön ayarını sil', { name: preset.name })}
                  onClick={() => setLocal((list) => list.filter((p) => p.name !== preset.name))}>×</button>
              </span>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
