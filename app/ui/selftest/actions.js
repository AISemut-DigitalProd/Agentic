const nativeAttachShadow = Element.prototype.attachShadow;
window.pointerShadows = [];
Element.prototype.attachShadow = function (options) {
  const shadow = nativeAttachShadow.call(this, options);
  window.pointerShadows.push(shadow);
  return shadow;
};

const byId = (id) => document.getElementById(id);

window.resetFixture = () => {
  window.dblCount = 0;
  window.canvasClicks = [];
  window.drawEvents = [];
  window.targetClicks = [];
  window.dragLog = {};
  window.keyLog = [];
  window.submitted = 0;
  byId('count').textContent = '0';
  byId('text-input').value = '';
  byId('editable').textContent = '';
  byId('color').value = '';
  byId('agree').checked = false;
  byId('menu').classList.remove('open');
  byId('key-input').value = '';
  document.querySelectorAll('#__agentic_pointer_host').forEach((host) => host.remove());
  document.activeElement?.blur?.();
  window.scrollTo(0, 0);
  return true;
};

window.pointerElement = () => {
  if (!document.querySelector('#__agentic_pointer_host')) return null;
  const shadow = window.pointerShadows[window.pointerShadows.length - 1];
  return shadow ? shadow.firstChild : null;
};

byId('counter-btn').addEventListener('click', () => {
  byId('count').textContent = String(Number(byId('count').textContent) + 1);
});
byId('counter-btn').addEventListener('dblclick', () => {
  window.dblCount += 1;
});
byId('menu').addEventListener('mouseover', () => byId('menu').classList.add('open'));
for (const type of ['pointerdown', 'pointermove', 'pointerup']) {
  byId('pad').addEventListener(type, () => window.drawEvents.push(type));
}
const padContext = byId('pad').getContext('2d');
padContext.fillStyle = '#000';
padContext.font = 'bold 34px sans-serif';
padContext.textAlign = 'center';
padContext.textBaseline = 'middle';
padContext.fillText('TAP', 50, 50);
byId('pad').addEventListener('click', (event) => window.canvasClicks.push([event.offsetX, event.offsetY]));
const targetContext = byId('target').getContext('2d');
targetContext.fillStyle = '#c0392b';
targetContext.beginPath();
targetContext.arc(50, 50, 30, 0, Math.PI * 2);
targetContext.fill();
byId('target').addEventListener('click', (event) => window.targetClicks.push([event.offsetX, event.offsetY]));
document.addEventListener('pointerdown', (event) => (window.dragLog.down = event.target.id));
document.addEventListener('pointerup', (event) => (window.dragLog.up = event.target.id));
byId('key-input').addEventListener('keydown', (event) => {
  window.keyLog.push((event.ctrlKey ? 'ctrl+' : '') + event.key);
});
byId('keys-form').addEventListener('submit', (event) => {
  event.preventDefault();
  window.submitted += 1;
});

window.revealLater = (delayMs) => {
  setTimeout(() => {
    const late = document.createElement('p');
    late.id = 'late';
    late.textContent = 'Arrived late';
    document.body.appendChild(late);
  }, delayMs);
  return true;
};

window.resetFixture();
