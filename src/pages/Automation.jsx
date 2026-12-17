import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Row, Switch } from '../components/Controls.jsx';
import AppRules from '../components/AppRules.jsx';
import ShortcutOptions from '../components/ShortcutOptions.jsx';
import { presetsFor } from '../lib/labels.js';
import { isMac } from '../lib/platform.js';
import { pct, t } from '../lib/i18n.js';

const EVENTS = [
  ['on_remove', t('Kulaklığı çıkarınca'), t('Bir ya da iki kulaklığı çıkardığında')],
  ['on_wear', t('İkisini de takınca'), t('İki kulaklık da kulağına girdiğinde')],
];

export default function Automation({ device }) {
  const [config, setConfig] = useState(null);
  const [track, setTrack] = useState(null);
  const [shortcuts, setShortcuts] = useState([]);
  const [draft, setDraft] = useState({ eq: '', volume: null });
  const [error, setError] = useState(null);
  const { data } = device;
  const presets = [...presetsFor(data.profile), ...(data.eq?.custom ?? []).map((c) => ({ id: c.id, label: c.name }))];
  const presetName = (id) => presets.find((p) => p.id === id)?.label ?? t('Profil {id}', { id });

  useEffect(() => {
    invoke('get_automation').then((view) => {
      setConfig(view.config);
      setTrack(view.track);
    }).catch((e) => setError(String(e)));
    invoke('list_shortcuts').then(setShortcuts).catch(() => {});
    const stop = listen('track', ({ payload }) => setTrack(payload));
    return () => { stop.then((off) => off()); };
  }, []);

  if (!config) return <p className="hint">{error ?? t('Yükleniyor…')}</p>;

  const save = (patch) => {
    const next = { ...config, ...patch };
    setConfig(next);
    setError(null);
    invoke('set_automation', { config: next }).catch((e) => setError(String(e)));
  };

  const remember = (kind) => {
    const rule = {
      kind,
      artist: track.artist,
      title: kind === 'track' ? track.title : '',
      eq: draft.eq === '' ? null : Number(draft.eq),
      volume: draft.volume,
    };
    const others = config.rules.filter((r) => !(r.kind === kind && r.artist === rule.artist && r.title === rule.title));
    save({ rules: [...others, rule] });
  };
  const useVolume = (on) => {
    if (!on) return setDraft((d) => ({ ...d, volume: null }));
    return invoke('output_volume').then((v) => setDraft((d) => ({ ...d, volume: v ?? 50 })));
  };
  const empty = draft.eq === '' && draft.volume === null;

  return (
    <div className="columns">
      <div className="stack">
        <section className="panel">
          <h3>{t('Şarkıya göre ses')}</h3>
          <Row title={t('Çalan şarkıyı izle')} detail={isMac ? t('Spotify ve Müzik. İlk açışta macOS izin sorar.') : t('Medya kontrollerinde görünen oynatıcılar')}>
            <Switch label={t('Çalan şarkıyı izle')} checked={config.songs} onChange={(songs) => save({ songs })} />
          </Row>
          {config.songs && !track && <p className="hint">{isMac ? t('Spotify ya da Müzik’te bir şarkı çal.') : t('Bir oynatıcıda şarkı çal.')}</p>}
          {config.songs && track && (
            <>
              <div className="track"><small>{t('Şu an çalıyor')} · {track.app}</small><b>{track.title}</b><span>{track.artist}</span></div>
              <Row title={t('Ses profili')}>
                <select aria-label={t('Ses profili')} value={draft.eq} onChange={(e) => setDraft((d) => ({ ...d, eq: e.target.value }))}>
                  <option value="">{t('Değiştirme')}</option>
                  {presets.map((p) => <option key={p.id} value={p.id}>{p.label}</option>)}
                </select>
              </Row>
              <Row title={t('Ses seviyesi')} detail={isMac ? t('Mac’in ses seviyesi, yavaşça değişir') : t('Bilgisayarın ses seviyesi, yavaşça değişir')}>
                {draft.volume !== null && (
                  <>
                    <input type="range" className="volume" min="0" max="100" value={draft.volume} aria-label={t('Ses seviyesi')}
                      onChange={(e) => setDraft((d) => ({ ...d, volume: Number(e.target.value) }))} />
                    <output>{pct(draft.volume)}</output>
                  </>
                )}
                <Switch label={t('Ses seviyesini de ayarla')} checked={draft.volume !== null} onChange={useVolume} />
              </Row>
              <div className="actions">
                <button type="button" className="solid" disabled={empty} onClick={() => remember('track')}>{t('Bu şarkı için hatırla')}</button>
                <button type="button" className="outline" disabled={empty} onClick={() => remember('artist')}>{t('Bu sanatçı için')}</button>
              </div>
            </>
          )}
        </section>

        {config.rules.length > 0 && (
          <section className="panel">
            <h3>{t('Kurallar')}</h3>
            {config.rules.map((rule, index) => (
              <Row key={`${rule.kind}-${rule.artist}-${rule.title}`} title={rule.kind === 'track' ? rule.title : rule.artist}
                detail={[rule.kind === 'track' ? rule.artist : t('Tüm şarkıları'), rule.eq != null && presetName(rule.eq),
                  rule.volume != null && t('ses {level}', { level: pct(rule.volume) })].filter(Boolean).join(' · ')}>
                <button type="button" className="outline" onClick={() => save({ rules: config.rules.filter((_, i) => i !== index) })}>{t('Sil')}</button>
              </Row>
            ))}
          </section>
        )}
      </div>

      <div className="stack">
        <section className="panel">
          <h3>{t('Kulaklıktan kısayol')}</h3>
          {EVENTS.map(([key, title, detail]) => (
            <Row key={key} title={title} detail={detail}>
              <select aria-label={title} value={config[key] ?? ''} onChange={(e) => save({ [key]: e.target.value || null })}>
                <option value="">{t('Yok')}</option>
                <ShortcutOptions value={config[key]} shortcuts={shortcuts} />
              </select>
              {config[key] && (
                <button type="button" className="outline" onClick={() => invoke('test_shortcut', { name: config[key] })}>{t('Dene')}</button>
              )}
            </Row>
          ))}
          <p className="hint">{isMac ? t('Listede Kestirmeler uygulamasındaki kısayolların görünür.') : t('Listede kısayol klasörüne koyduğun dosyalar görünür.')} {t('Dokunma ve kaydırma işlemleri Hareketler sayfasında.')}</p>
          <div className="actions">
            <button type="button" className="outline" onClick={() => invoke('list_shortcuts').then(setShortcuts)}>{t('Listeyi yenile')}</button>
            {!isMac && <button type="button" className="outline" onClick={() => invoke('open_shortcuts')}>{t('Kısayol klasörünü aç')}</button>}
          </div>
        </section>
        <AppRules config={config} save={save} shortcuts={shortcuts} />
        {error && <p className="hint" role="alert">{error}</p>}
      </div>
    </div>
  );
}
