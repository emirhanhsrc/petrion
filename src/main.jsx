import React from 'react';
import { createRoot } from 'react-dom/client';
import { MotionConfig } from 'motion/react';
import App from './App.jsx';
import Mini from './Mini.jsx';
import './styles/app.css';
import { startLanguage } from './lib/i18n.js';

startLanguage();

const isMini = window.location.hash === '#mini';
document.documentElement.dataset.window = isMini ? 'mini' : 'main';

createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <MotionConfig reducedMotion="user" transition={{ type: 'spring', bounce: 0, duration: 0.4 }}>
      {isMini ? <Mini /> : <App />}
    </MotionConfig>
  </React.StrictMode>,
);
