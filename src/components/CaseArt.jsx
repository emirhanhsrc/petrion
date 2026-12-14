import { motion } from 'motion/react';
import { t } from '../lib/i18n.js';
import { CASES, CLOSED } from '../lib/finish.js';

const SPRING = { type: 'spring', bounce: 0.14, duration: 0.8 };

/** The case is shut until the earbuds are connected, then opens. */
export default function CaseArt({ finish, open }) {
  return (
    <motion.div className="hero-art" initial={{ opacity: 0, y: 18 }} animate={{ opacity: 1, y: 0 }} transition={SPRING}>
      {/* Revealed from the base upwards, as if the lid were lifting. */}
      <motion.img src={CASES[finish]} alt={open ? t('Şarj kutusu') : ''} draggable={false} initial={false}
        animate={{ opacity: open ? 1 : 0, clipPath: open ? 'inset(0% 0% 0% 0%)' : 'inset(46% 0% 0% 0%)' }}
        transition={{ clipPath: SPRING, opacity: { duration: 0.25, delay: open ? 0 : 0.2 } }} />
      <motion.img src={CLOSED[finish]} alt={open ? '' : t('Şarj kutusu')} draggable={false} initial={false}
        animate={{ opacity: open ? 0 : 1, y: open ? -14 : 0 }}
        transition={{ y: SPRING, opacity: { duration: 0.3, delay: open ? 0.08 : 0.15 } }} />
    </motion.div>
  );
}
