import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { lang, t } from './i18n.js';

const EMPTY = { link: 'searching', name: null, address: null, last_sync: null, data: {} };

export const LINK_LABEL = {
  searching: t('Aranıyor…'),
  bluetooth_off: t('Bluetooth kapalı'),
  not_paired: t('Eşleştirilmemiş'),
  disconnected: t('Bağlı değil'),
  connecting: t('Bağlanıyor…'),
  connected: t('Bağlı'),
  unreachable: t('Yanıt yok'),
};

export const LINK_HELP = {
  searching: t('Bluetooth kontrol ediliyor…'),
  bluetooth_off: t('Kulaklığını görmek için Bluetooth’u aç.'),
  not_paired: t('Kulaklığını Bluetooth ayarlarından eşleştir, sonra buraya dön.'),
  disconnected: t('Kulaklığı kutudan çıkar ya da buradan bağlan.'),
  connecting: t('Kontrol kanalı açılıyor…'),
  unreachable: t('Kulaklık ses için bağlı ama kontrol isteklerine yanıt vermiyor. Otomatik olarak tekrar denenecek.'),
  connected: t('Ayarlar kulaklıktan okunuyor…'),
};

/** Live snapshot from the Rust side plus the actions that change it. */
export function useDevice() {
  const [state, setState] = useState(EMPTY);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  const pending = useRef(0);

  useEffect(() => {
    let alive = true;
    let received = false;
    const unlisten = listen('state', ({ payload }) => {
      received = true;
      if (alive) setState(payload);
    });
    unlisten
      .then(() => invoke('get_state'))
      .then((snapshot) => alive && !received && setState(snapshot))
      .catch((e) => alive && setError(String(e)));
    return () => {
      alive = false;
      unlisten.then((stop) => stop());
    };
  }, []);

  useEffect(() => {
    if (!error) return undefined;
    const timer = setTimeout(() => setError(null), 5000);
    return () => clearTimeout(timer);
  }, [error]);

  const perform = useCallback(async (action) => {
    pending.current += 1;
    setBusy(true);
    setError(null);
    try {
      await invoke('perform', { action });
      return true;
    } catch (e) {
      setError(String(e));
      return false;
    } finally {
      pending.current -= 1;
      setBusy(pending.current > 0);
    }
  }, []);

  const set = useCallback((setting) => perform({ type: 'set', setting }), [perform]);

  return { state, data: state.data, connected: state.link === 'connected', busy, error, perform, set };
}

/** "az önce", "2 dk önce" — refreshed while mounted. */
export function useAgo(timestamp) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 10_000);
    return () => clearInterval(timer);
  }, []);
  if (!timestamp) return '—';
  const seconds = Math.max(0, Math.round((now - timestamp) / 1000));
  if (seconds < 45) return t('az önce');
  if (seconds < 3600) return t('{m} dk önce', { m: Math.max(1, Math.round(seconds / 60)) });
  return new Date(timestamp).toLocaleTimeString(lang, { hour: '2-digit', minute: '2-digit' });
}
