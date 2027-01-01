const PAGES_MENU_LABEL = 'Menu';

function pgMenuButton() {
  const label = typeof t === 'function' ? t('nav.menu') : PAGES_MENU_LABEL;
  const menu = pgIconButton('menu', label, () => toggleSidebar());
  menu.classList.add('pg-menu-btn');
  return menu;
}

function pgBuildHead(page) {
  const head = pgEl('header', 'subp-head');
  const left = pgEl('div', 'subp-l');
  const titles = pgEl('div', 'subp-titles');
  const titleText = typeof shellPageTitle === 'function' ? shellPageTitle(page) : page.title;
  const descText = typeof shellPageDesc === 'function' ? shellPageDesc(page) : (page.description || '');
  const titleEl = pgEl('h1', 'subp-title', titleText);
  const descEl = page.description ? pgEl('p', 'subp-desc', descText) : null;
  titles.append(titleEl);
  if (descEl) titles.append(descEl);
  const menuBtn = pgMenuButton();
  left.append(menuBtn, titles);
  const actions = pgEl('div', 'subp-actions');
  head.append(left, actions);
  page.__headRefs = { titleEl, descEl, menuBtn };
  return { head, actions };
}

function pgRefreshHeads() {
  if (typeof Shell === 'undefined' || !Array.isArray(Shell.pages)) return;
  Shell.pages.forEach(page => {
    const refs = page.__headRefs;
    if (!refs) return;
    if (refs.titleEl) refs.titleEl.textContent = typeof shellPageTitle === 'function' ? shellPageTitle(page) : page.title;
    if (refs.descEl) refs.descEl.textContent = typeof shellPageDesc === 'function' ? shellPageDesc(page) : (page.description || '');
    if (refs.menuBtn && typeof t === 'function') {
      const m = t('nav.menu');
      refs.menuBtn.title = m;
      refs.menuBtn.setAttribute('aria-label', m);
    }
  });
}

function pgBuildPane(page) {
  const pane = pgEl('div', 'pane pg-pane');
  pane.id = SHELL_PANE_PREFIX + page.name;
  pane.hidden = true;
  const { head, actions } = pgBuildHead(page);
  const body = pgEl('div', 'list');
  pane.append(head, body);
  document.getElementById('pane-agent').before(pane);
  return { pane, head, actions, body };
}

function pgRegister(page) {
  const view = pgBuildPane(page);
  page.setup(view);
  shellRegister(page);
  return view;
}

function pgOpen(page) {
  shellOpenPage(page);
}

if (typeof i18nOnChange === 'function') i18nOnChange(() => pgRefreshHeads());
