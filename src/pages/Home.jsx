import { Headphones } from 'lucide-react';
import { motion } from 'motion/react';
import Brand from '../components/Brand.jsx';
import CaseArt from '../components/CaseArt.jsx';
import Icon from '../components/Icons.jsx';
import NoiseControl from '../components/NoiseControl.jsx';
import { Row, Switch } from '../components/Controls.jsx';
import { LINK_HELP, useAgo } from '../lib/device.js';
import { duration, minutesLeft } from '../lib/history.js';
import { eqName, percent } from '../lib/labels.js';
import { t } from '../lib/i18n.js';

const TOGGLES = [
  ['auto_pause', t('Takma algılama'), t('Kulaklığı çıkarınca müziği durdur')],
  ['low_latency', t('Düşük gecikme'), t('Oyun ve video için')],
  ['quality_priority', t('Ses kalitesi önceliği'), t('Daha yüksek bit hızı')],
];

function worn(wear, side) {
  if (!wear) return ['unknown', t('Bilinmiyor')];
  return wear[side] ? ['in', t('Kulakta')] : ['out', t('Takılı değil')];
}

export default function Home({ device, finish, log, go }) {
  const { state, data, connected, busy, perform, set } = device;
  const { battery, wear } = data;
  const synced = useAgo(state.last_sync);
  const estimate = (key) => {
    const minutes = minutesLeft(log, key);
    return minutes === null ? null : t('≈ {time} kaldı', { time: duration(minutes) });
  };
  const note = (cell, fallback) => (cell?.charging ? t('Şarj oluyor') : fallback);

  const profile = data.profile;
  const single = profile?.single_battery;
  // The picture shows earbuds in a case, so headsets and neckbands get an icon.
  const pictured = !single;
  const stats = single ? [
    [t('Pil'), percent({ level: battery?.single }), { level: battery?.single }, ''],
  ] : [
    [t('Sol'), percent(battery?.left), battery?.left, note(battery?.left, estimate('l') ?? t('Sol kulaklık'))],
    [t('Sağ'), percent(battery?.right), battery?.right, note(battery?.right, estimate('r') ?? t('Sağ kulaklık'))],
    [t('Kutu'), percent(battery?.case), battery?.case, note(battery?.case, t('Şarj kutusu'))],
  ];

  return (
    <div className="home">
      <section className="hero frame">
        <div className="frame-inner">
          <div className="hero-head">
            <span className="eyebrow" lang="en">{state.name?.startsWith('HONOR') ? 'Honor' : 'Huawei'}</span>
            <h1><Brand name={state.name} /></h1>
            {profile && !profile.tested && <span className="untested">{t('Denenmedi')}</span>}
            <span className="slashline" />
          </div>
          {pictured ? <CaseArt finish={finish} open={connected} />
            : <div className={connected ? 'hero-art generic' : 'hero-art generic off'}><Headphones size={150} strokeWidth={0.7} aria-hidden="true" /></div>}
          {!single && <div className="ears">
            {[['left', t('Sol kulaklık')], ['right', t('Sağ kulaklık')]].map(([side, label]) => {
              const [tone, text] = connected ? worn(wear, side) : ['unknown', '—'];
              return (
                <div key={side} className={`ear ${tone}`}>
                  <i />
                  <span><small>{label}</small><b>{text}</b></span>
                </div>
              );
            })}
          </div>}
          {profile && !profile.tested && <p className="hint">{t('Bu model henüz denenmedi. Bazı ayarlar eksik ya da yanlış olabilir.')}</p>}
          {connected && !single && !wear && <p className="hint">{t('Takılma durumu, bir kulaklığı takıp çıkarınca görünür.')}</p>}
          <span className="hatch" />
        </div>
      </section>

      <div className="home-side">
        {connected && data.anc ? (
          <NoiseControl anc={data.anc} levels={profile.anc_levels} set={set} busy={busy} />
        ) : (
          <div className="panel offline">
            <p>{LINK_HELP[state.link]}</p>
            {['disconnected', 'unreachable'].includes(state.link) && (
              <button type="button" className="solid" disabled={busy} onClick={() => perform({ type: 'connect' })}>{t('Bağlan')}</button>
            )}
          </div>
        )}
        {connected && TOGGLES.some(([key]) => data[key] != null) && (
          <section className="panel">
            {TOGGLES.filter(([key]) => data[key] != null).map(([key, title, detail]) => (
              <Row key={key} title={title} detail={detail}>
                <Switch label={title} checked={data[key]} disabled={busy} onChange={(value) => set({ kind: 'toggle', key, value })} />
              </Row>
            ))}
          </section>
        )}
      </div>

      <section className="stats" aria-label={t('Güncel durum')}>
        {stats.map(([label, value, cell, caption]) => (
          <div key={label} className="stat">
            <span>{label}{cell?.charging && <Icon name="bolt" size={11} />}</span>
            <strong>{value}</strong>
            <span className="meter"><motion.i className={cell?.level != null && cell.level <= 20 ? 'low' : ''}
              initial={{ scaleX: 0 }} animate={{ scaleX: (cell?.level ?? 0) / 100 }} /></span>
            <small>{caption}</small>
          </div>
        ))}
        <button type="button" className="stat" disabled={!data.eq} onClick={() => go('equalizer')}>
          <span>{t('Ses profili')}</span>
          <strong className="word">{eqName(data.eq, profile) ?? '—'}</strong>
          <small>{t('Değiştir →')}</small>
        </button>
        <button type="button" className="stat" disabled={busy || !connected} onClick={() => perform({ type: 'refresh' })}>
          <span>{t('Son eşitleme')}</span>
          <strong className="word">{synced}</strong>
          <small>{t('Yenile ↻')}</small>
        </button>
      </section>
    </div>
  );
}
