import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import Brand from './components/Brand.jsx';
import Icon from './components/Icons.jsx';
import Logo from './components/Logo.jsx';
import NoiseControl from './components/NoiseControl.jsx';
import Placeholder from './components/Placeholder.jsx';
import { LINK_LABEL, useDevice } from './lib/device.js';
import { percent } from './lib/labels.js';
import { t } from './lib/i18n.js';

export default function Mini() {
  const device = useDevice();
  const { state, data, connected, busy, error, set } = device;
  const [pinned, setPinned] = useState(false);
  const pin = () => invoke('set_mini_pinned', { pinned: !pinned }).then(() => setPinned(!pinned));

  return (
    <div className="mini">
      <header data-tauri-drag-region>
        <Logo markOnly height={26} />
        <div data-tauri-drag-region>
          <strong data-tauri-drag-region><Brand name={state.name} /></strong>
          <small data-tauri-drag-region><i className={`dot ${state.link}`} />{LINK_LABEL[state.link]}</small>
        </div>
        <button type="button" className="icon" aria-label={t('Üstte tut')} aria-pressed={pinned} onClick={pin}><Icon name="pin" size={15} /></button>
        <button type="button" className="icon" aria-label={t('Uygulamayı aç')} onClick={() => invoke('open_main')}><Icon name="open" size={15} /></button>
      </header>
      {connected ? (
        <>
          {data.battery && (
            <div className="stats">
              {(data.profile.single_battery ? [[t('Pil'), { level: data.battery.single }]]
                : [[t('Sol'), data.battery.left], [t('Sağ'), data.battery.right], [t('Kutu'), data.battery.case]]).map(([label, cell]) => (
                <div key={label} className="stat">
                  <span>{label}{cell.charging && <Icon name="bolt" size={11} />}</span>
                  <strong>{percent(cell)}</strong>
                </div>
              ))}
            </div>
          )}
          <NoiseControl anc={data.anc} levels={data.profile.anc_levels} set={set} busy={busy} />
        </>
      ) : (
        <Placeholder device={device} />
      )}
      {error && <p className="hint" role="alert">{error}</p>}
    </div>
  );
}
