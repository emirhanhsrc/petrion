// Battery samples kept on this Mac, and the estimate derived from them.
import { useEffect, useState } from 'react';
import { t } from './i18n.js';

const STORE = 'battery-log';
const KEEP = 24 * 3600 * 1000;

function load() {
  try {
    const list = JSON.parse(localStorage.getItem(STORE));
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}

export function useBatteryLog(battery) {
  const [log, setLog] = useState(load);
  const left = battery?.left.level ?? null;
  const right = battery?.right.level ?? null;
  const box = battery?.case.level ?? null;
  const charging = Boolean(battery?.left.charging || battery?.right.charging);

  useEffect(() => {
    if (left === null && right === null) return undefined;
    const record = () => setLog((previous) => {
      const sample = { t: Date.now(), l: left, r: right, c: box, charging };
      const next = [...previous.filter((s) => sample.t - s.t < KEEP), sample];
      localStorage.setItem(STORE, JSON.stringify(next));
      return next;
    });
    record();
    const timer = setInterval(record, 5 * 60 * 1000);
    return () => clearInterval(timer);
  }, [left, right, box, charging]);

  return log;
}

/**
 * Minutes left for one earbud, from how fast it has drained since it last
 * charged or was disconnected. `null` until there is enough to go on.
 */
export function minutesLeft(log, key) {
  let start = log.length - 1;
  while (start > 0) {
    const a = log[start - 1];
    const b = log[start];
    if (a.charging || b.t - a.t > 12 * 60 * 1000 || a[key] == null || a[key] < b[key]) break;
    start -= 1;
  }
  const first = log[start];
  const last = log[log.length - 1];
  if (!first || last.charging || Date.now() - last.t > 12 * 60 * 1000) return null;
  const spent = first[key] - last[key];
  const minutes = (last.t - first.t) / 60000;
  if (!(spent >= 5 && minutes >= 20)) return null;
  return Math.round((last[key] * minutes) / spent);
}

export const duration = (minutes) =>
  minutes >= 60 ? t('{h} sa {m} dk', { h: Math.floor(minutes / 60), m: minutes % 60 }) : t('{m} dk', { m: minutes });
