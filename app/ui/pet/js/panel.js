const OPEN_CLASS = 'open';
const TAB_ARROW_STEP = { ArrowLeft: -1, ArrowRight: 1 };

const panelEl = byId('panel');
const petWrapEl = byId('petWrap');
const backdropEl = byId('backdrop');
const stageEl = byId('stage');
const tabEls = Array.from(document.querySelectorAll('.tab'));

const setPanel = open => {
  petUi.panelOpen = open;
  panelEl.classList.toggle(OPEN_CLASS, open);
  backdropEl.classList.toggle(OPEN_CLASS, open);
  stageEl.classList.toggle('panel-open', open);
  petWrapEl.setAttribute('aria-expanded', String(open));
  if (open) hideBubble();
  syncWindowSize();
};

const selectTab = tab => {
  tabEls.forEach(el => {
    const active = el === tab;
    el.classList.toggle('active', active);
    el.setAttribute('aria-selected', String(active));
    el.tabIndex = active ? 0 : -1;
    const pane = byId(el.getAttribute('aria-controls'));
    pane.classList.toggle('active', active);
    pane.hidden = !active;
  });
  tab.focus();
};

const onTabKey = event => {
  const step = TAB_ARROW_STEP[event.key];
  if (!step) return;
  event.preventDefault();
  const index = tabEls.indexOf(event.currentTarget);
  selectTab(tabEls[(index + step + tabEls.length) % tabEls.length]);
};

tabEls.forEach(tab => {
  tab.addEventListener('click', () => selectTab(tab));
  tab.addEventListener('keydown', onTabKey);
});

backdropEl.addEventListener('click', () => setPanel(false));
byId('btnPanelClose').addEventListener('click', () => setPanel(false));
byId('bubbleClose').addEventListener('click', hideBubble);
byId('bubbleCare').addEventListener('click', () => {
  setPanel(true);
  selectTab(tabEls[0]);
});
window.addEventListener('blur', () => {
  if (petUi.panelOpen && !petUi.dragging) setPanel(false);
});
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && petUi.panelOpen) setPanel(false);
});
