import { Row } from '../components/Controls.jsx';
import NoiseControl from '../components/NoiseControl.jsx';
import { ANC_MODES } from '../lib/labels.js';
import { isMac } from '../lib/platform.js';
import { t } from '../lib/i18n.js';

export default function Noise({ device }) {
  const { data, busy, set } = device;
  const mode = ANC_MODES.find((m) => m.id === data.anc.mode) ?? ANC_MODES[2];
  return (
    <div className="stack">
      <p className="blurb" aria-live="polite">{mode.blurb}</p>
      <NoiseControl anc={data.anc} levels={data.profile.anc_levels} set={set} busy={busy} large />
      <section className="panel">
        <Row title={t('Her yerden değiştir')} detail={t('Modlar arasında sırayla geçer')}><kbd>{isMac ? '⌥ ⌘ N' : 'Ctrl Alt N'}</kbd></Row>
        <Row title={t('Kulaklıktan değiştir')} detail={t('Basılı tutma hareketini Hareketler sayfasından ayarla')}><kbd>{t('Basılı tut')}</kbd></Row>
      </section>
    </div>
  );
}
