const BE_OPTIONS = [
  ['integrated', 'Integrated WKWebView (Default · Built-in VPN & Privacy Shield)'],
  ['slancar_mcp', 'Slancar Browser MCP (Control live Slancar Browser tabs)'],
  ['chrome_cdp', 'Chrome DevTools Protocol (Control Google Chrome via CDP)']
];
const BE_EDITORS = [
  ['code', 'VS Code (code)'],
  ['cursor', 'Cursor (cursor)'],
  ['agy', 'Antigravity (agy)'],
  ['zed', 'Zed (zed)'],
  ['open', 'macOS Default App (open)']
];

const BROWSER_ENGINE_PAGE = {
  name: 'browser_engine',
  group: 'system',
  icon: 'globe',
  title: 'Browser Engine',
  description: 'Choose how MochiAgent drives web pages: built-in WKWebView, Slancar Browser MCP, or Chrome DevTools (CDP).',
  setup(view) {
    view.actions.append(pgButton('Refresh status', 'secondary small', () => this.open(), 'refresh'));
    const pickCard = pgCard('Active browser backend', 'Applies immediately to all browser tools and page observation.');
    this.backend = pgEl('select', 'pg-input');
    this.backend.replaceChildren(...BE_OPTIONS.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    this.cdpUrl = pgInput('text', 'http://127.0.0.1:9222');
    this.editor = pgEl('select', 'pg-input');
    this.editor.replaceChildren(...BE_EDITORS.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    const grid = pgEl('div', 'pg-grid');
    grid.append(
      pgField('Chrome CDP endpoint', this.cdpUrl, 'Default: http://127.0.0.1:9222'),
      pgField('Default code editor (Pilot)', this.editor, 'Used by editor_open in MochiPilot.')
    );
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Save & Activate', 'primary', () => this.save(), 'check'),
      pgButton('Launch Chrome (CDP :9222)', 'secondary', () => this.launchChrome(), 'play')
    );
    pickCard.append(pgField('Browser engine', this.backend), grid, actions);
    this.statusCard = pgCard('Live backend diagnostics', 'Real-time availability of Integrated WKWebView, Slancar MCP bridge, and Chrome CDP.');
    this.statusList = pgEl('div', 'pg-stack-list');
    this.statusCard.append(this.statusList);
    this.chromeTabs = pgEl('div', 'pg-stack-list');
    this.statusCard.append(this.chromeTabs);
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(pickCard, this.statusCard);
    view.body.append(stack);
  },
  save() {
    send({
      op: 'browserBackendSave',
      backend: this.backend.value,
      chromeCdpUrl: this.cdpUrl.value.trim(),
      editorCommand: this.editor.value
    });
  },
  launchChrome() {
    const m = this.cdpUrl.value.match(/:(\d+)/);
    const port = m ? Number(m[1]) : 9222;
    send({ op: 'chromeLaunchCdp', port });
    setTimeout(() => this.open(), 1800);
  },
  render(payload) {
    this.backend.value = payload.backend || 'integrated';
    this.cdpUrl.value = payload.chromeCdpUrl || 'http://127.0.0.1:9222';
    this.editor.value = payload.editorCommand || 'code';
    const items = [
      ['Integrated WKWebView', payload.integrated],
      ['Slancar Browser MCP', payload.slancarMcp],
      ['Chrome DevTools CDP', payload.chromeCdp]
    ];
    this.statusList.replaceChildren(...items.map(([name, info]) => {
      const ok = Boolean(info?.available);
      return pgRow(name, String(info?.status || 'Unknown'), [pgBadge(ok ? 'Ready' : 'Offline', ok ? 'ok' : 'warn')], 'globe');
    }));
    const pages = Array.isArray(payload.chromeCdp?.pages) ? payload.chromeCdp.pages : [];
    if (pages.length) {
      this.chromeTabs.replaceChildren(
        pgSection('Chrome CDP Tabs', pages.length),
        ...pages.map(p => pgRow(p.title || '(untitled)', p.url || '', [], 'link'))
      );
    } else {
      this.chromeTabs.replaceChildren();
    }
    if (payload.notice) pgToast(payload.notice, 'ok');
  },
  open() { send({ op: 'browserBackendPage' }); }
};

window.browserBackendRender = payload => { if (payload) BROWSER_ENGINE_PAGE.render(payload); };
pgRegister(BROWSER_ENGINE_PAGE);
