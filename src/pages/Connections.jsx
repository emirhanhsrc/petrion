import { Row, Switch } from '../components/Controls.jsx';
import Icon from '../components/Icons.jsx';
import { isMac } from '../lib/platform.js';
import { t } from '../lib/i18n.js';

export default function Connections({ device }) {
  const { data, busy, set } = device;
  const { enabled, peers } = data.dual;
  return (
    <div className="stack">
      <section className="panel">
        <Row title={t('Çift bağlantı')} detail={t('Kulaklık aynı anda iki cihaza bağlı kalır')}>
          <Switch label={t('Çift bağlantı')} checked={enabled} disabled={busy} onChange={(value) => set({ kind: 'dual_enabled', value })} />
        </Row>
      </section>
      <section className="panel">
        <h3>{t('Kulaklığın hatırladığı cihazlar')}</h3>
        {peers.length === 0 && <p className="hint">{t('Kulaklık henüz bir cihaz listesi göndermedi.')}</p>}
        {peers.map((peer) => (
          <div key={peer.address} className="peer">
            <Icon name={peer.this_mac || /mac|book|pc|laptop/i.test(peer.name) ? 'laptop' : 'phone'} size={22} />
            <div className="row-text">
              <span>{peer.name || t('Adsız cihaz')}{peer.this_mac && <em>{isMac ? t('Bu Mac') : t('Bu bilgisayar')}</em>}{peer.preferred && <em>{t('Tercihli')}</em>}</span>
              <small>
                {peer.playing ? t('Ses çalıyor') : peer.connected ? t('Bağlı') : t('Bağlı değil')} · {peer.address.match(/../g)?.join(':').toUpperCase()}
              </small>
            </div>
            {!peer.preferred && (
              <button type="button" className="outline" disabled={busy}
                onClick={() => set({ kind: 'peer_preferred', address: peer.address })}>{t('Tercih et')}</button>
            )}
            {!peer.this_mac && (
              <button type="button" className={peer.connected ? 'outline' : 'solid'} disabled={busy}
                onClick={() => set({ kind: 'peer_connect', address: peer.address, connect: !peer.connected })}>
                {peer.connected ? t('Kes') : t('Bağla')}
              </button>
            )}
          </div>
        ))}
      </section>
    </div>
  );
}
