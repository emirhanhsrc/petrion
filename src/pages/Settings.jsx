import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Row, Switch } from '../components/Controls.jsx';
import Segmented from '../components/Segmented.jsx';
import { useAgo } from '../lib/device.js';
import { languageName, percent } from '../lib/labels.js';
import { isMac } from '../lib/platform.js';
import { choice, lang, LANGUAGES, setLanguage as setAppLanguage, t } from '../lib/i18n.js';

const FINISHES = [{ id: 'white', label: t('Beyaz') }, { id: 'black', label: t('Siyah') }, { id: 'purple', label: t('Mor') }];
const LINES = [['l', t('Sol')], ['r', t('Sağ')], ['c', t('Kutu')]];

function History({ log }) {
  if (log.length < 2) return <p className="hint">{t('Grafik, pil seviyesi değiştikçe oluşur.')}</p>;
  const from = log[0].t;
  const span = Math.max(60_000, log[log.length - 1].t - from);
  const points = (key) => log.filter((s) => s[key] != null)
    .map((s) => `${((s.t - from) / span) * 600},${110 - s[key]}`).join(' ');
  const clock = (t) => new Date(t).toLocaleTimeString(lang, { hour: '2-digit', minute: '2-digit' });
  return (
    <>
      <svg className="history" viewBox="0 0 600 120" preserveAspectRatio="none" role="img" aria-label={t('Pil seviyesi geçmişi')}>
        {[10, 60, 110].map((y) => <path key={y} d={`M0 ${y}H600`} className="grid" />)}
        {LINES.map(([key]) => <polyline key={key} points={points(key)} className={`line ${key}`} />)}
      </svg>
      <div className="legend">
        <span>{clock(from)}</span>
        {LINES.map(([key, label]) => <b key={key} className={key}>{label}</b>)}
        <span>{clock(from + span)}</span>
      </div>
    </>
  );
}

export default function Settings({ device, finish, setFinish, log }) {
  const { state, data, connected, busy, set, perform } = device;
  const [prefs, setPrefs] = useState(null);
  const [error, setError] = useState(null);
  const [reveal, setReveal] = useState(false);
  const [language, setLanguage] = useState('');
  const synced = useAgo(state.last_sync);

  useEffect(() => {
    invoke('get_prefs').then(setPrefs).catch((e) => setError(String(e)));
  }, []);

  const update = (patch) => {
    const next = { ...prefs, ...patch };
    setError(null);
    invoke('set_prefs', { prefs: next }).then(() => setPrefs(next)).catch((e) => setError(String(e)));
  };

  const info = data.info ?? {};
  const facts = [
    [t('Ad'), state.name],
    [t('Destek'), data.profile && (data.profile.tested ? t('Denendi') : t('Denenmedi'))],
    [t('Model'), info.model],
    [t('Alt model'), info.submodel],
    [t('Yazılım sürümü'), info.firmware],
    [t('Donanım sürümü'), info.hardware],
    [t('Bluetooth adresi'), state.address?.toUpperCase().replaceAll('-', ':')],
    [t('Son eşitleme'), synced],
  ].filter(([, value]) => value);
  const serials = [
    [t('Seri numarası'), info.serial],
    [t('Sol kulaklık seri no'), info.left_serial],
    [t('Sağ kulaklık seri no'), info.right_serial],
  ].filter(([, value]) => value);

  return (
    <div className="columns">
      <div className="stack">
        <section className="panel">
          <h3>{t('Cihaz bilgileri')}</h3>
          {facts.map(([title, value]) => <Row key={title} title={title}><span className="selectable">{value}</span></Row>)}
          {serials.map(([title, value]) => (
            <Row key={title} title={title}>
              <span className="selectable">{reveal ? value : '•••• ' + value.slice(-4)}</span>
            </Row>
          ))}
          {info.other?.length > 0 && (
            <details>
              <summary>{t('Ham alanlar ({n})', { n: info.other.length })}</summary>
              {info.other.map(([id, value]) => <Row key={id} title={t('Alan {id}', { id })}><code className="selectable">{value}</code></Row>)}
            </details>
          )}
          <div className="actions">
            {serials.length > 0 && (
              <button type="button" className="outline" onClick={() => setReveal((v) => !v)}>
                {reveal ? t('Seri numaralarını gizle') : t('Seri numaralarını göster')}
              </button>
            )}
            <button type="button" className="outline" disabled={busy} onClick={() => perform({ type: 'refresh' })}>{t('Yenile')}</button>
          </div>
        </section>
      </div>

      <div className="stack">
        <section className="panel">
          <h3>{t('Pil geçmişi')}</h3>
          {data.battery && !data.profile.single_battery && (
            <Row title={t('Şu an')}>{t('Sol')} {percent(data.battery.left)} · {t('Sağ')} {percent(data.battery.right)} · {t('Kutu')} {percent(data.battery.case)}</Row>
          )}
          <History log={log} />
        </section>

        {connected && data.languages && (
          <section className="panel">
            <h3>{t('Sesli uyarı dili')}</h3>
            <Row title={t('Kulaklığın konuşma dili')} detail={t('Kulaklık mevcut dili bildirmiyor')}>
              <select aria-label={t('Sesli uyarı dili')} value={language} onChange={(e) => setLanguage(e.target.value)}>
                <option value="">{t('Seç…')}</option>
                {data.languages.map((code) => <option key={code} value={code}>{languageName(code)}</option>)}
              </select>
              <button type="button" className="solid" disabled={busy || !language}
                onClick={() => set({ kind: 'language', code: language })}>{t('Uygula')}</button>
            </Row>
          </section>
        )}

        <section className="panel">
          <h3>{isMac ? t('Bu Mac') : t('Bu bilgisayar')}</h3>
          {!data.profile?.single_battery && <Row title={t('Kulaklık rengi')} detail={t('Yalnızca görseli değiştirir')}>
            <Segmented label={t('Kulaklık rengi')} options={FINISHES} value={finish} onChange={setFinish} />
          </Row>}
          <Row title={t('Uygulama dili')} detail={t('Menü çubuğu ve sesli uyarılar da değişir')}>
            <select aria-label={t('Uygulama dili')} value={choice} onChange={(e) => setAppLanguage(e.target.value)}>
              <option value="system">{t('Otomatik (sistem dili)')}</option>
              {LANGUAGES.map((l) => <option key={l.id} value={l.id}>{l.label}</option>)}
            </select>
          </Row>
          {prefs && (
            <>
              <Row title={t('Girişte aç')} detail={isMac ? t('Menü çubuğunda sessizce başlar') : t('Sistem tepsisinde sessizce başlar')}>
                <Switch label={t('Girişte aç')} checked={prefs.launch_at_login} onChange={(v) => update({ launch_at_login: v })} />
              </Row>
              <Row title={t('Bildirimler')} detail={t('Bağlantı ve düşük pil')}>
                <Switch label={t('Bildirimler')} checked={prefs.notifications} onChange={(v) => update({ notifications: v })} />
              </Row>
            </>
          )}
          {error && <p className="hint" role="alert">{error}</p>}
        </section>
      </div>
    </div>
  );
}
