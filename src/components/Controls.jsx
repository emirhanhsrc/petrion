import { motion } from 'motion/react';
import { t } from '../lib/i18n.js';

export function Row({ title, detail, children }) {
  return (
    <div className="row">
      <div className="row-text">
        <span>{title}</span>
        {detail && <small>{detail}</small>}
      </div>
      <div className="row-control">{children}</div>
    </div>
  );
}

export function Switch({ label, checked, onChange, disabled }) {
  return (
    <button type="button" role="switch" aria-label={label} aria-checked={checked} disabled={disabled}
      className="switch" onClick={() => onChange(!checked)}>
      <motion.span className="switch-knob" initial={false} animate={{ x: checked ? 16 : 0 }} />
    </button>
  );
}

export function Select({ label, value, codes, names, onChange, disabled }) {
  return (
    <select aria-label={label} value={value} disabled={disabled} onChange={(e) => onChange(Number(e.target.value))}>
      {!codes.includes(value) && <option value={value} disabled>{t('Bilinmiyor')} ({value})</option>}
      {codes.map((code) => <option key={code} value={code}>{names[code]}</option>)}
    </select>
  );
}
