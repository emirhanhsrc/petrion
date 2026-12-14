import { Row, Select } from '../components/Controls.jsx';
import MacActions from '../components/MacActions.jsx';
import { CALL_ACTIONS, CYCLES, PRESS_ACTIONS, SWIPE_ACTIONS, TAP_ACTIONS } from '../lib/labels.js';
import { t } from '../lib/i18n.js';

const PER_SIDE = [
  { key: 'double_tap', title: t('Çift dokunma'), names: TAP_ACTIONS },
  { key: 'triple_tap', title: t('Üç kez dokunma'), names: TAP_ACTIONS },
  { key: 'long_press', title: t('Basılı tutma'), names: PRESS_ACTIONS },
  { key: 'long_cycle', title: t('Basılı tutunca geçilen modlar'), names: CYCLES },
];

export default function Gestures({ device }) {
  const { data, busy, set } = device;
  const change = (gesture, side) => (code) => set({ kind: 'gesture', gesture, side, code });
  return (
    <div className="stack">
      <div className="sides">
        {['left', 'right'].map((side) => (
          <section key={side} className="panel">
            <h3><span className="side-badge">{side === 'left' ? 'L' : 'R'}</span>{side === 'left' ? t('Sol kulaklık') : t('Sağ kulaklık')}</h3>
            {PER_SIDE.map(({ key, title, names }) => {
              const gesture = data[key];
              if (!gesture || gesture[side] === null) return null;
              // The hold cycle only matters when holding switches noise control.
              if (key === 'long_cycle' && data.long_press && data.long_press[side] !== 10) return null;
              return (
                <Row key={key} title={title}>
                  <Select label={`${title}, ${side}`} value={gesture[side]} codes={gesture.options} names={names}
                    disabled={busy} onChange={change(key, side)} />
                </Row>
              );
            })}
          </section>
        ))}
      </div>
      {(data.swipe != null || data.double_tap?.in_call != null) && (
        <section className="panel">
          <h3>{t('İki kulaklık')}</h3>
          {data.swipe != null && (
            <Row title={t('Yukarı / aşağı kaydırma')}>
              <Select label={t('Kaydırma')} value={data.swipe} codes={[0, -1]} names={SWIPE_ACTIONS} disabled={busy} onChange={change('swipe', null)} />
            </Row>
          )}
          {data.double_tap?.in_call != null && (
            <Row title={t('Aramada çift dokunma')}>
              <Select label={t('Aramada çift dokunma')} value={data.double_tap.in_call} codes={data.double_tap.call_options}
                names={CALL_ACTIONS} disabled={busy} onChange={change('double_tap_call', null)} />
            </Row>
          )}
        </section>
      )}
      <MacActions device={device} />
    </div>
  );
}
