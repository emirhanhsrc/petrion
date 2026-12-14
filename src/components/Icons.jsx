import {
  AudioLines, Ban, Bluetooth, Ear, ExternalLink, Headphones, Laptop, Pin, RefreshCw, Smartphone, VolumeX, Zap,
} from 'lucide-react';

const ICONS = {
  noise: AudioLines, off: Ban, bluetooth: Bluetooth, aware: Ear, open: ExternalLink, earbuds: Headphones,
  laptop: Laptop, pin: Pin, refresh: RefreshCw, phone: Smartphone, cancel: VolumeX, bolt: Zap,
};

export default function Icon({ name, size = 18 }) {
  const Glyph = ICONS[name];
  return <Glyph size={size} strokeWidth={1.7} aria-hidden="true" />;
}
