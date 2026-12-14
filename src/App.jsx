import { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import Logo from './components/Logo.jsx';
import Placeholder from './components/Placeholder.jsx';
import { LINK_LABEL, useDevice } from './lib/device.js';
import { useFinish } from './lib/finish.js';
import { useBatteryLog } from './lib/history.js';
import Automation from './pages/Automation.jsx';
import Connections from './pages/Connections.jsx';
import Equalizer from './pages/Equalizer.jsx';
import Gestures from './pages/Gestures.jsx';
import Home from './pages/Home.jsx';
import Noise from './pages/Noise.jsx';
import Settings from './pages/Settings.jsx';
import { isMac } from './lib/platform.js';
import { t } from './lib/i18n.js';

// `needs` decides whether a page has anything to show for this hardware.
const PAGES = [
  { id: 'home', label: t('Genel'), page: Home },
  { id: 'noise', label: t('Gürültü'), title: t('Sessizlik senin elinde'), page: Noise, needs: (d) => d.anc },
  { id: 'equalizer', label: t('Ekolayzır'), title: t('Sesini şekillendir'), page: Equalizer, needs: (d) => d.eq },
  { id: 'gestures', label: t('Hareketler'), title: t('Dokunuşla yönet'), page: Gestures, needs: (d) => d.double_tap || d.triple_tap || d.long_press || d.swipe != null },
  { id: 'automation', label: t('Otomasyon'), title: t('Kendiliğinden olsun'), page: Automation },
  { id: 'connections', label: t('Bağlantılar'), title: t('Aynı anda iki cihaz'), page: Connections, needs: (d) => d.dual },
  { id: 'settings', label: t('Cihaz'), title: t('Her ayrıntı'), page: Settings },
];

export default function App() {
  const device = useDevice();
  const [finish, setFinish] = useFinish();
  const log = useBatteryLog(device.data.battery);
  const { state, data, connected, busy, error, perform } = device;
  const [current, setCurrent] = useState(() => sessionStorage.getItem('page') ?? 'home');
  useEffect(() => sessionStorage.setItem('page', current), [current]);
  const entry = PAGES.find((p) => p.id === current);
  const ready = !entry.needs || (connected && entry.needs(data));
  const Page = entry.page;
  const canToggle = connected || state.link === 'disconnected' || state.link === 'unreachable';

  // ⌘1…⌘7 switch sections, as in other Mac utilities.
  useEffect(() => {
    const onKey = (e) => {
      const target = PAGES[Number(e.key) - 1];
      if ((isMac ? e.metaKey : e.ctrlKey) && !e.altKey && target) {
        e.preventDefault();
        setCurrent(target.id);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return (
    <div className="app">
      <header className="topbar" data-tauri-drag-region>
        <Logo />
        <nav aria-label={t('Bölümler')}>
          {PAGES.map((page) => (
            <button key={page.id} type="button" aria-current={current === page.id ? 'page' : undefined}
              onClick={() => setCurrent(page.id)}>
              {page.label}
              {current === page.id && <motion.i layoutId="underline" />}
            </button>
          ))}
        </nav>
        <span className="status"><i className={`dot ${state.link}`} />{LINK_LABEL[state.link]}</span>
        <button type="button" className="outline" disabled={!canToggle || busy}
          onClick={() => perform({ type: connected ? 'disconnect' : 'connect' })}>
          {connected ? t('Bağlantıyı kes') : t('Bağlan')}
        </button>
      </header>

      <motion.main key={current} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.2 }}>
        {current === 'home' ? <Home device={device} finish={finish} log={log} go={setCurrent} /> : (
          <div className="subpage">
            <span className="eyebrow">{entry.label}</span>
            <h2>{entry.title}</h2>
            <span className="slashline" />
            {ready || current === 'settings' || current === 'automation'
              ? <Page device={device} finish={finish} setFinish={setFinish} log={log} />
              : <Placeholder device={device} />}
          </div>
        )}
      </motion.main>

      <AnimatePresence>
        {error && (
          <motion.div className="toast" role="alert" initial={{ opacity: 0, y: 16 }} animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 16 }}>
            {error}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
