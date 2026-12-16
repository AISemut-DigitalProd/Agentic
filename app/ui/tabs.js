const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const tabsEl = document.getElementById('tabs');
const UNTITLED = 'New Tab';

function tabButton(tab, activeId) {
  const el = document.createElement('div');
  el.className = tab.id === activeId ? 'tab active' : 'tab';
  el.title = tab.url;
  const title = document.createElement('span');
  title.className = 'title';
  title.textContent = tab.title || tab.url || UNTITLED;
  const close = document.createElement('button');
  close.className = 'close';
  close.type = 'button';
  close.textContent = '×';
  close.addEventListener('click', (event) => {
    event.stopPropagation();
    invoke('tab_close', { id: tab.id });
  });
  el.append(title, close);
  el.addEventListener('click', () => invoke('tab_select', { id: tab.id }));
  return el;
}

function render(session) {
  const tabs = session.tabs || [];
  tabsEl.replaceChildren(...tabs.map((tab) => tabButton(tab, session.active)));
}

document.getElementById('new-tab').addEventListener('click', () => invoke('tab_new', {}));
listen('tabsChanged', (event) => render(event.payload));
invoke('tab_list').then(render);
