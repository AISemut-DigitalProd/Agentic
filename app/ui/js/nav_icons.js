const NAV_ICON_ATTRIBUTES = 'width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"';
const NAV_DEFAULT_ICON_PATH = '<circle cx="12" cy="12" r="3"/>';
const NAV_ICON_PATHS = {
  runs: '<path d="M7 4l13 8-13 8z"/>',
  memsearch: '<circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/>',
  history: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  usage: '<path d="M5 20V10M12 20V4M19 20v-7"/>',
  permissions: '<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>',
  settings: '<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>',
  cliAgents: '<path d="M4 6l5 6-5 6M12 18h8"/>'
};

function navIconSvg(pageName) {
  const paths = NAV_ICON_PATHS[pageName] || NAV_DEFAULT_ICON_PATH;
  return '<svg ' + NAV_ICON_ATTRIBUTES + '>' + paths + '</svg>';
}
