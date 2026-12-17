import { availableGroups as groups, PREFIX } from '../lib/actions.js';
import { t } from '../lib/i18n.js';

/** The choices of a shortcut picker: ready-made actions, then the user's own. */
export default function ShortcutOptions({ value, shortcuts }) {
  const known = shortcuts.includes(value)
    || groups.some(([, actions]) => actions.some(([id]) => PREFIX + id === value));
  const own = shortcuts.map((name) => <option key={name} value={name}>{name}</option>);
  return (
    <>
      {value && !known && <option value={value}>{value}</option>}
      {groups.map(([group, actions]) => (
        <optgroup key={group} label={group}>
          {actions.map(([id, label]) => <option key={id} value={PREFIX + id}>{label}</option>)}
        </optgroup>
      ))}
      {groups.length > 0 && own.length > 0 ? <optgroup label={t('Kestirmelerim')}>{own}</optgroup> : own}
    </>
  );
}
