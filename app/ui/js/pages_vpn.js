const VPN_MODES = [
  ['off', 'Off (Direct connection)'],
  ['doh_dpi', 'Built-in Private Tunnel (Encrypted DoH + Anti-DPI)'],
  ['proxy', 'Built-in Proxy (SOCKS5 / HTTP / HTTPS)']
];
const VPN_SCHEMES = [
  ['socks5', 'SOCKS5'],
  ['http', 'HTTP CONNECT'],
  ['https', 'HTTPS (TLS Proxy)']
];

const VPN_PAGE = {
  name: 'vpn',
  group: 'safety',
  icon: 'globe',
  title: 'VPN & Shield',
  description: 'Built-in encrypted DoH anti-DPI browser tunnel, proxy routing, and ad/tracker privacy shield.',
  setup(view) {
    this.statusBox = pgEl('div', 'pg-status');
    this.sysVpnRow = pgEl('div', 'sm-bar');
    const netCard = pgCard('Browser VPN & Tunnel', 'Routes MochiAgent browser traffic via macOS Network.framework — no admin password required.');
    this.mode = pgEl('select', 'pg-input');
    this.mode.replaceChildren(...VPN_MODES.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    this.mode.onchange = () => this.syncVisibility();
    this.doh = pgEl('select', 'pg-input');
    this.dohField = pgField('DNS-over-HTTPS provider', this.doh, 'Encrypts DNS queries and prevents ISP DNS poisoning.');
    this.scheme = pgEl('select', 'pg-input');
    this.scheme.replaceChildren(...VPN_SCHEMES.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    this.host = pgInput('text', '127.0.0.1 or proxy.example.com');
    this.port = pgInput('number', '1080');
    this.proxyGrid = pgEl('div', 'pg-grid');
    this.proxyGrid.append(
      pgField('Proxy protocol', this.scheme),
      pgField('Proxy host', this.host),
      pgField('Proxy port', this.port)
    );
    this.bypass = pgInput('text', 'localhost, 127.0.0.1, ::1, *.local');
    netCard.append(
      this.statusBox,
      this.sysVpnRow,
      pgField('Tunnel mode', this.mode),
      this.dohField,
      this.proxyGrid,
      pgField('Bypass domains', this.bypass, 'Comma-separated hostnames that connect directly.')
    );
    const shieldCard = pgCard('Privacy Shield', 'Protects every browser tab automatically on load.');
    this.adShield = pgToggle('Ad & tracker blocker + Cookie auto-reject + GPC', 'Blocks common ad/analytics scripts, clicks cookie reject banners, and sends Global Privacy Control.');
    shieldCard.append(this.adShield.row);
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Apply & Save', 'primary', () => this.save(), 'check'),
      pgButton('Test tunnel / Check IP', 'secondary', () => this.test(), 'zap')
    );
    this.testResult = pgEl('div', 'pg-status');
    this.testResult.hidden = true;
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(netCard, shieldCard, actions, this.testResult);
    view.body.append(stack);
  },
  syncVisibility() {
    this.dohField.hidden = this.mode.value !== 'doh_dpi';
    this.proxyGrid.hidden = this.mode.value !== 'proxy';
  },
  save() {
    send({
      op: 'vpnSave',
      mode: this.mode.value,
      dohProvider: this.doh.value,
      proxyScheme: this.scheme.value,
      proxyHost: this.host.value.trim(),
      proxyPort: Number(this.port.value) || 1080,
      bypassDomains: this.bypass.value.trim(),
      adShield: this.adShield.input.checked
    });
  },
  test() {
    this.testResult.hidden = false;
    this.testResult.classList.remove('pg-error');
    this.testResult.textContent = 'Testing tunnel connectivity...';
    send({ op: 'vpnTest' });
  },
  render(payload) {
    this.mode.value = payload.mode || 'off';
    const providers = Array.isArray(payload.dohProviders) ? payload.dohProviders : [];
    this.doh.replaceChildren(...providers.map(p => { const o = pgEl('option', '', p.label); o.value = p.id; return o; }));
    this.doh.value = payload.dohProvider || 'cloudflare';
    this.scheme.value = payload.proxyScheme || 'socks5';
    this.host.value = payload.proxyHost || '';
    this.port.value = String(payload.proxyPort || 1080);
    this.bypass.value = payload.bypassDomains || 'localhost, 127.0.0.1, ::1, *.local';
    this.adShield.input.checked = payload.adShield !== false;
    this.statusBox.textContent = payload.status || 'Direct connection (Off)';
    this.statusBox.classList.toggle('pg-error', payload.ok === false);
    const vpns = Array.isArray(payload.systemVpns) ? payload.systemVpns : [];
    this.sysVpnRow.replaceChildren(
      pgBadge(vpns.length ? ('System VPN: ' + vpns.join(', ')) : 'No system VPN active', vpns.length ? 'ok' : 'info')
    );
    this.syncVisibility();
    if (payload.error) pgToast(payload.error, 'danger');
    else if (payload.notice) pgToast(payload.notice, 'ok');
  },
  renderTest(payload) {
    this.testResult.hidden = false;
    this.testResult.textContent = payload?.text || '';
    this.testResult.classList.toggle('pg-error', payload?.ok === false);
  },
  open() { send({ op: 'vpnPage' }); }
};

window.vpnRender = payload => { if (payload) VPN_PAGE.render(payload); };
window.vpnTestResult = payload => { if (payload) VPN_PAGE.renderTest(payload); };
pgRegister(VPN_PAGE);
