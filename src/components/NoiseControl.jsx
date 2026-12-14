import { motion } from 'motion/react';
import { ANC_LEVELS, ANC_MODES } from '../lib/labels.js';
import Icon from './Icons.jsx';
import Segmented from './Segmented.jsx';
import { t } from '../lib/i18n.js';

export default function NoiseControl({ anc, levels = [], set, busy, large = false }) {
  if (!anc) return null;
  const offered = ANC_LEVELS.filter((level) => levels.includes(level.id));
  return (
    <div className={large ? 'noise large' : 'noise'}>
      <div className="modes" role="radiogroup" aria-label={t('Gürültü kontrolü')}>
        {ANC_MODES.map((mode) => {
          const active = anc.mode === mode.id;
          return (
            <motion.button key={mode.id} type="button" role="radio" aria-checked={active} disabled={busy}
              whileTap={{ scale: 0.97 }} className="mode"
              onClick={() => !active && set({ kind: 'anc_mode', mode: mode.id })}>
              <span className="mode-face">
                {active && <span className="ribbon">{t('Aktif')}</span>}
                <Icon name={mode.icon} size={large ? 34 : 24} />
                <b>{large ? mode.label : mode.short}</b>
              </span>
            </motion.button>
          );
        })}
      </div>
      {offered.length > 0 && <Segmented label={t('Engelleme seviyesi')} options={offered} value={anc.mode === 1 ? anc.level : null}
        disabled={busy || anc.mode !== 1} onChange={(level) => set({ kind: 'anc_level', level })} />}
    </div>
  );
}
