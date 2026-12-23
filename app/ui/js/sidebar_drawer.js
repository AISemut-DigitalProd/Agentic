const SIDEBAR_OPEN_CLASS = 'side-open';
const SIDEBAR_DISMISS_SELECTOR = '.cx-navrow, .cx-thread, .cx-new';
const ESCAPE_KEY = 'Escape';

function setSidebarOpen(open) {
  document.body.classList.toggle(SIDEBAR_OPEN_CLASS, open);
}

function toggleSidebar() {
  setSidebarOpen(!document.body.classList.contains(SIDEBAR_OPEN_CLASS));
}

document.getElementById('sideToggle').onclick = toggleSidebar;
document.getElementById('sideCollapse').onclick = () => setSidebarOpen(false);
document.getElementById('cxBackdrop').onclick = () => setSidebarOpen(false);
document.addEventListener('keydown', event => {
  if (event.key === ESCAPE_KEY) setSidebarOpen(false);
});
document.getElementById('cxSidebar').addEventListener('click', event => {
  if (event.target.closest(SIDEBAR_DISMISS_SELECTOR)) setSidebarOpen(false);
});
