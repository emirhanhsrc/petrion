import mark from '../assets/brand/perion-isaret.svg';
import lockup from '../assets/brand/perion-yatay.svg';

/** The Perion identity, used as delivered: white on dark, never recoloured. */
export default function Logo({ markOnly = false, height = 32 }) {
  return <img className="logo" src={markOnly ? mark : lockup} height={height} alt="Perion" draggable={false} />;
}
