import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Row } from './Controls.jsx';
import ShortcutOptions from './ShortcutOptions.jsx';
import { actionLabel } from '../lib/actions.js';
import { t } from '../lib/i18n.js';

const TRIGGERS = [
  ['on_hold', t('Basılı tutunca')],
  ['control_up', t('Kontrol modunda yukarı kaydırınca')],
  ['control_down', t('Kontrol modunda aşağı kaydırınca')],
  ['on_remove', t('Kulaklığı çıkarınca')],
  ['on_wear', t('İkisini de takınca')],
];

/** “While Chrome is in front, holding does this.” Other apps keep the normal choice. */
export default function AppRules({ config, save, shortcuts }) {
  const [apps, setApps] = useState([]);
  const [draft, setDraft] = useState({ trigger: 'on_hold', app: '', action: '' });
  const refresh = () => invoke('list_apps').then(setApps).catch(() => {});
  useEffect(() => { refresh(); }, []);

  const rules = config.app_rules ?? [];
  const change = (key) => (e) => setDraft((d) => ({ ...d, [key]: e.target.value }));
  const add = () => {
    const others = rules.filter((r) => !(r.trigger === draft.trigger && r.app === draft.app));
    save({ app_rules: [...others, draft] });
    setDraft((d) => ({ ...d, app: '', action: '' }));
  };
  const label = (trigger) => TRIGGERS.find(([id]) => id === trigger)?.[1] ?? trigger;

  return (
    <section className="panel">
      <h3>{t('Uygulamaya göre')}</h3>
      {rules.map((rule, index) => (
        <Row key={`${rule.trigger}-${rule.app}`} title={`${rule.app} · ${label(rule.trigger)}`} detail={actionLabel(rule.action)}>
          <button type="button" className="outline" onClick={() => invoke('test_shortcut', { name: rule.action })}>{t('Dene')}</button>
          <button type="button" className="outline" onClick={() => save({ app_rules: rules.filter((_, i) => i !== index) })}>{t('Sil')}</button>
        </Row>
      ))}
      <Row title={t('Ne zaman')}>
        <select aria-label={t('Ne zaman')} value={draft.trigger} onChange={change('trigger')}>
          {TRIGGERS.map(([id, name]) => <option key={id} value={id}>{name}</option>)}
        </select>
      </Row>
      <Row title={t('Öndeki uygulama')} detail={t('Listede şu an açık olan uygulamalar görünür')}>
        <select aria-label={t('Öndeki uygulama')} value={draft.app} onFocus={refresh} onChange={change('app')}>
          <option value="">{t('Seç')}</option>
          {draft.app && !apps.includes(draft.app) && <option value={draft.app}>{draft.app}</option>}
          {apps.map((name) => <option key={name} value={name}>{name}</option>)}
        </select>
      </Row>
      <Row title={t('Yapılacak')}>
        <select aria-label={t('Yapılacak')} value={draft.action} onChange={change('action')}>
          <option value="">{t('Seç')}</option>
          <ShortcutOptions value={draft.action} shortcuts={shortcuts} />
        </select>
      </Row>
      <div className="actions">
        <button type="button" className="solid" disabled={!draft.app || !draft.action} onClick={add}>{t('Kural ekle')}</button>
      </div>
      <p className="hint">{t('Seçtiğin uygulama öndeyken bu eylem çalışır; diğer uygulamalarda yukarıda seçtiğin normal eylem çalışır. Basılı tutma kuralları mod değiştirme kapalıyken, kaydırma kuralları açıkken geçerlidir.')}</p>
    </section>
  );
}
