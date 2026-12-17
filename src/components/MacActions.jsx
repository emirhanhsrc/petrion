import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Row, Switch } from './Controls.jsx';
import { isMac } from '../lib/platform.js';
import ShortcutOptions from './ShortcutOptions.jsx';
import { t } from '../lib/i18n.js';

const NOISE_CONTROL = 10;

/** What the Mac does when the earbuds report a touch. */
export default function MacActions({ device }) {
  const [config, setConfig] = useState(null);
  const [shortcuts, setShortcuts] = useState([]);
  const [error, setError] = useState(null);
  const { data, state, busy, set } = device;

  const refresh = () => invoke('list_shortcuts').then(setShortcuts).catch(() => {});
  useEffect(() => {
    invoke('get_automation').then((view) => setConfig(view.config)).catch((e) => setError(String(e)));
    refresh();
  }, []);

  if (!config) return error ? <p className="hint" role="alert">{error}</p> : null;

  const save = (patch) => {
    const next = { ...config, ...patch };
    setConfig(next);
    setError(null);
    invoke('set_automation', { config: next }).catch((e) => setError(String(e)));
  };
  const openSwipe = () => set({ kind: 'gesture', gesture: 'swipe', side: null, code: 0 });
  const holdSides = ['left', 'right'].filter((side) => data.long_press?.[side] === NOISE_CONTROL);
  const swipes = (state.swipes_up ?? 0) + (state.swipes_down ?? 0);
  const setupModes = async () => {
    await set({ kind: 'gesture', gesture: 'long_press', side: 'right', code: NOISE_CONTROL });
    await set({ kind: 'gesture', gesture: 'long_press', side: 'left', code: -1 });
    if (data.swipe === -1) await openSwipe();
  };
  const toggleModes = (on) => {
    save({ hold_switches_mode: on });
    if (on) setupModes();
  };
  const picker = (key, label, empty) => (
    <>
      <select aria-label={label} value={config[key] ?? ''} onFocus={refresh}
        onChange={(e) => save({ [key]: e.target.value || null })}>
        <option value="">{empty}</option>
        <ShortcutOptions value={config[key]} shortcuts={shortcuts} />
      </select>
      {config[key] && (
        <button type="button" className="outline" onClick={() => invoke('test_shortcut', { name: config[key] })}>{t('Dene')}</button>
      )}
    </>
  );

  return (
    <section className="panel">
      <h3>{isMac ? t('Mac’te de yap') : t('Bilgisayarda da yap')}</h3>
      <Row title={t('Mod değiştirme')} detail={t('Sağda basılı tut: sesli olarak “Kontrol modu” ya da “Ses modu” denir')}>
        <Switch label={t('Mod değiştirme')} checked={config.hold_switches_mode} onChange={toggleModes} />
      </Row>
      {config.hold_switches_mode ? (
        <>
          {[['control_up', t('Kontrol modunda yukarı kaydırma'), t('Parlaklığı artır')],
            ['control_down', t('Kontrol modunda aşağı kaydırma'), t('Parlaklığı azalt')]].map(([key, title, fallback]) => (
              <Row key={key} title={title}>{picker(key, title, fallback)}</Row>
          ))}
          <p className="hint">{t('Ses modunda kaydırma yalnız sesi değiştirir. Kontrol modunda kulaklığın değiştirdiği ses, bilgisayarın sesiyle geri dengelenir.')}</p>
          {(holdSides.join() !== 'right' || data.swipe === -1) && (
            <Row title={t('Kulaklık ayarı eksik')} detail={t('Sağda basılı tutma ve kaydırma açık, solda basılı tutma kapalı olmalı')}>
              <button type="button" className="solid" disabled={busy} onClick={setupModes}>{t('Ayarla')}</button>
            </Row>
          )}
        </>
      ) : (
        <>
      <Row title={t('Basılı tutunca kestirme çalıştır')} detail={isMac ? t('Kestirmeler uygulamasındaki kısayolların') : t('Kısayol klasörüne koyduğun dosyalar')}>
        {picker('on_hold', t('Basılı tutunca kestirme'), t('Yok'))}
      </Row>
      {(config.on_hold || config.app_rules?.some((r) => r.trigger === 'on_hold')) && (
        <>
          {holdSides.length === 0 ? (
            <Row title={t('Basılı tutma kapalı')} detail={t('Kestirmenin çalışması için bir kulaklıkta açılmalı')}>
              <button type="button" className="solid" disabled={busy}
                onClick={() => set({ kind: 'gesture', gesture: 'long_press', side: 'left', code: NOISE_CONTROL })}>{t('Sol kulaklıkta aç')}</button>
              <button type="button" className="outline" disabled={busy}
                onClick={() => set({ kind: 'gesture', gesture: 'long_press', side: 'right', code: NOISE_CONTROL })}>{t('Sağda aç')}</button>
            </Row>
          ) : (
            <p className="hint">{holdSides.length === 2
              ? t('İki kulaklık da tetikler. Tek tarafta istiyorsan diğerinin basılı tutmasını “Yok” yap.')
              : holdSides[0] === 'left' ? t('Yalnız sol kulaklık tetikler.') : t('Yalnız sağ kulaklık tetikler.')}</p>
          )}
          <Row title={t('Gürültü modu değişmesin')} detail={t('Mod eski haline döner, hareket yalnız kestirme olur')}>
            <Switch label={t('Gürültü modu değişmesin')} checked={config.hold_keeps_mode} onChange={(v) => save({ hold_keeps_mode: v })} />
          </Row>
        </>
      )}
      <Row title={t('Kaydırınca ekran parlaklığı')} detail={t('Yukarı artırır, aşağı azaltır. Kulaklığın sesi de değişir.')}>
        <Switch label={t('Kaydırınca ekran parlaklığı')} checked={config.swipe_brightness} onChange={(v) => {
          save({ swipe_brightness: v });
          // The earbuds report swipes only while the gesture is assigned.
          if (v && data.swipe === -1) openSwipe();
        }} />
      </Row>
        </>
      )}
      {(config.swipe_brightness || config.hold_switches_mode) && (
        <Row title={t('Algılanan kaydırma')} detail={data.swipe === -1
          ? t('Kaydırma “Yok” olduğu için kulaklık bildirim göndermiyor')
          : t('Kulaklıkta kaydırdıkça bu sayı artmalı')}>
          {data.swipe === -1
            ? <button type="button" className="solid" disabled={busy} onClick={openSwipe}>{t('Kaydırmayı aç')}</button>
            : <output>↑ {state.swipes_up ?? 0} · ↓ {state.swipes_down ?? 0}{swipes === 0 && ` ${t('(henüz yok)')}`}</output>}
        </Row>
      )}
      {!isMac && (
        <div className="actions">
          <button type="button" className="outline" onClick={() => invoke('open_shortcuts')}>{t('Kısayol klasörünü aç')}</button>
        </div>
      )}
      <p className="hint">{t('Çift ve üç dokunmayı kulaklık kendi içinde işler ve hangi tarafa dokunduğunu bildirmez, bu yüzden onlara kestirme atanamıyor.')}</p>
      {error && <p className="hint" role="alert">{error}</p>}
    </section>
  );
}
