// Original renders, not a picture of any particular product.
import { useEffect, useState } from 'react';
import white from '../assets/case-white.png';
import black from '../assets/case-black.png';
import purple from '../assets/case-purple.png';
import closedWhite from '../assets/closed-white.png';
import closedBlack from '../assets/closed-black.png';
import closedPurple from '../assets/closed-purple.png';

export const CASES = { white, black, purple };
/** The same case shut, drawn on the same canvas. */
export const CLOSED = { white: closedWhite, black: closedBlack, purple: closedPurple };

/** The protocol does not report the colour, so the owner picks it. */
export function useFinish() {
  const [finish, setFinish] = useState(() => {
    const stored = localStorage.getItem('finish');
    return stored in CASES ? stored : 'white';
  });
  useEffect(() => localStorage.setItem('finish', finish), [finish]);
  return [finish, setFinish];
}
