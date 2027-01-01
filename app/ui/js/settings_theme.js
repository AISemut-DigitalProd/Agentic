const SETTINGS_THEME_LABELS = {
  system: 'System', dark: 'Dark', light: 'Light', gundam: 'Gundam (RX-78-2)',
  midnight: 'Midnight Indigo', nord: 'Nord Frost', sakura: 'Sakura Kyoto', emerald: 'Emerald Brass'
};
const SETTINGS_THEME_SWATCHES = {
  system: ['#0e0f11', '#f7f7f5', '#e8a33d'],
  dark: ['#0e0f11', '#181a1e', '#e8a33d'],
  light: ['#f7f7f5', '#ffffff', '#b8700f'],
  gundam: ['#0f1f40', '#f2f5fa', '#d62828'],
  midnight: ['#07080c', '#121622', '#6366f1'],
  nord: ['#21252e', '#2e3440', '#88c0d0'],
  sakura: ['#2d1f2b', '#fcf8f6', '#c25279'],
  emerald: ['#070d0c', '#13201c', '#10b981']
};

function settingsThemeLabel(mode) {
  if (typeof t === 'function') {
    const key = 'settings.theme.' + mode;
    const translated = t(key);
    if (translated !== key) return translated;
  }
  return SETTINGS_THEME_LABELS[mode] || mode;
}

function settingsThemeLabels() {
  const map = {};
  Object.keys(SETTINGS_THEME_LABELS).forEach(mode => { map[mode] = settingsThemeLabel(mode); });
  return map;
}

function renderThemeSwatches(themes, active) {
  if (!SETTINGS_PAGE.themeSwatches) return;
  SETTINGS_PAGE.themeSwatches.replaceChildren(...themes.map(mode => {
    const colors = SETTINGS_THEME_SWATCHES[mode] || SETTINGS_THEME_SWATCHES.dark;
    const btn = pgEl('button', 'theme-swatch' + (mode === active ? ' on' : ''));
    btn.type = 'button';
    btn.dataset.themeMode = mode;
    const dots = pgEl('span', 'theme-swatch-dots');
    colors.forEach(c => { const i = pgEl('i'); i.style.background = c; dots.append(i); });
    btn.append(dots, pgEl('span', '', settingsThemeLabel(mode)));
    btn.onclick = () => {
      SETTINGS_PAGE.theme.value = mode;
      if (typeof shellApplyTheme === 'function') shellApplyTheme(mode);
      send({ op: 'themeSet', theme: mode });
    };
    return btn;
  }));
}

function settingsSyncThemeSwatches(mode) {
  if (SETTINGS_PAGE.theme) SETTINGS_PAGE.theme.value = mode;
  if (!SETTINGS_PAGE.themeSwatches) return;
  SETTINGS_PAGE.themeSwatches.querySelectorAll('.theme-swatch').forEach(btn => {
    btn.classList.toggle('on', btn.dataset.themeMode === mode);
  });
}
