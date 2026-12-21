const FLIP_CLASS = 'flip';

const bindEvents = () => {
  petListen('petState', renderView);
  petListen('petSpeak', bubble => showBubble(bubble.text, bubble.expression, false));
  petListen('petFlip', facingLeft => petWrapEl.classList.toggle(FLIP_CLASS, facingLeft));
};

const start = async () => {
  bindEvents();
  renderView(await petInvoke('ready'));
};

document.addEventListener('DOMContentLoaded', start);
