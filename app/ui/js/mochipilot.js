const PILOT_SCOPES = [
  ['desktop', 'GUI'],
  ['files', 'Files'],
  ['terminal', 'Terminal'],
  ['mcp', 'MCP'],
  ['editor', 'Editor']
];
const PILOT_BACKENDS = [
  ['integrated', 'Browser: Integrated'],
  ['slancar_mcp', 'Browser: Slancar MCP'],
  ['chrome_cdp', 'Browser: Chrome CDP']
];

const MOCHI_PILOT = {
  state: {
    active: false,
    accessibility: true,
    screenRecording: true,
    browserBackend: 'integrated',
    scopes: { desktop: true, files: true, terminal: true, mcp: true, editor: true }
  },
  btn: null,
  banner: null,
  mount() {
    const topRight = document.querySelectorAll('.topbar-group')[1];
    if (topRight && !document.getElementById('pilotToggleBtn')) {
      const btn = document.createElement('button');
      btn.id = 'pilotToggleBtn';
      btn.type = 'button';
      btn.className = 'pilot-btn';
      btn.title = 'Toggle MochiPilot full desktop, file, terminal, MCP & editor mode (Shift+Cmd+K)';
      btn.innerHTML = uiIcon('target', 14) + '<span>Pilot</span>';
      btn.onclick = () => send({ op: 'pilotToggle' });
      topRight.prepend(btn);
      this.btn = btn;
    }
    const anchor = document.getElementById('handoffBanner');
    if (anchor && !document.getElementById('pilotBanner')) {
      const bar = document.createElement('div');
      bar.id = 'pilotBanner';
      bar.className = 'pilot-banner';
      bar.hidden = true;
      anchor.after(bar);
      this.banner = bar;
    }
    window.addEventListener('keydown', e => {
      if (e.metaKey && e.shiftKey && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        send({ op: 'pilotToggle' });
      }
    });
    send({ op: 'pilotStatus' });
  },
  render(payload) {
    this.state = {
      ...this.state,
      ...payload,
      scopes: { ...this.state.scopes, ...(payload.scopes || {}) }
    };
    if (this.btn) this.btn.classList.toggle('on', Boolean(this.state.active));
    if (!this.banner) return;
    this.banner.hidden = !this.state.active;
    if (!this.state.active) return;
    const accOk = Boolean(this.state.accessibility);
    const scrOk = Boolean(this.state.screenRecording);
    this.banner.replaceChildren();
    this.banner.append(pgEl('span', 'pilot-label', 'MochiPilot'));
    PILOT_SCOPES.forEach(([key, label]) => {
      const on = Boolean(this.state.scopes[key]);
      const chip = pgEl('button', 'pilot-chip' + (on ? ' on' : ''), label);
      chip.type = 'button';
      chip.onclick = () => send({ op: 'pilotScope', [key]: !on });
      this.banner.append(chip);
    });
    const engine = pgEl('select', 'pg-input pilot-engine');
    engine.replaceChildren(...PILOT_BACKENDS.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    engine.value = this.state.browserBackend || 'integrated';
    engine.onchange = () => send({ op: 'browserBackendSave', backend: engine.value });
    this.banner.append(
      engine,
      pgBadge(accOk ? 'Accessibility: OK' : 'Accessibility: Grant', accOk ? 'ok' : 'warn'),
      pgBadge(scrOk ? 'Screen: OK' : 'Screen: Grant', scrOk ? 'ok' : 'warn')
    );
    if (!accOk) {
      this.banner.append(pgButton('Enable Accessibility', 'ghost small', () => send({ op: 'pilotOpenPrivacy', pane: 'accessibility' })));
    }
    if (!scrOk) {
      this.banner.append(pgButton('Enable Screen Recording', 'ghost small', () => send({ op: 'pilotOpenPrivacy', pane: 'screen' })));
    }
  }
};

window.pilotRender = payload => { if (payload) MOCHI_PILOT.render(payload); };
document.addEventListener('DOMContentLoaded', () => MOCHI_PILOT.mount());
