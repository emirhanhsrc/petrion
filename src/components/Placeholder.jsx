import { invoke } from '@tauri-apps/api/core';
import { LINK_HELP, LINK_LABEL } from '../lib/device.js';
import { t } from '../lib/i18n.js';

/** Shown in place of controls whenever there is nothing real to display. */
export default function Placeholder({ device }) {
  const { state, perform, busy } = device;
  const canConnect = state.link === 'disconnected' || state.link === 'unreachable';
  return (
    <div className="placeholder">
      <h2>{LINK_LABEL[state.link]}</h2>
      <p>{LINK_HELP[state.link]}</p>
      <div className="actions">
        {canConnect && (
          <button type="button" className="solid" disabled={busy} onClick={() => perform({ type: 'connect' })}>{t('Bağlan')}</button>
        )}
        {(state.link === 'not_paired' || state.link === 'bluetooth_off') && (
          <button type="button" className="solid" onClick={() => invoke('open_bluetooth_settings')}>{t('Bluetooth ayarları')}</button>
        )}
      </div>
    </div>
  );
}
