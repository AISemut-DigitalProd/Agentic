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
  settingsOpen: false,
  btn: null,
  railBtn: null,
  dock: null,
  els: {},
  mount() {
    const railBtn = document.getElementById('shellPilot');
    if (railBtn && !railBtn.dataset.wired) {
      railBtn.dataset.wired = '1';
      railBtn.innerHTML = uiIcon('target', 18) + '<span class="shell-rail-label">Pilot</span>';
      railBtn.onclick = () => send({ op: 'pilotToggle' });
      this.railBtn = railBtn;
    }
    const actions = document.querySelector('.topbar-actions');
    if (actions && !document.getElementById('pilotToggleBtn')) {
      const btn = document.createElement('button');
      btn.id = 'pilotToggleBtn';
      btn.type = 'button';
      btn.className = 'pilot-btn';
      btn.title = 'Toggle MochiPilot floating island (Shift+Cmd+K)';
      btn.innerHTML = uiIcon('target', 14) + '<span>Pilot</span>';
      btn.onclick = () => send({ op: 'pilotToggle' });
      actions.prepend(btn);
      this.btn = btn;
    }
    if (!document.getElementById('pilotBanner')) {
      const dock = document.createElement('div');
      dock.id = 'pilotBanner';
      dock.className = 'mp-dock';
      dock.setAttribute('aria-label', 'MochiPilot');
      dock.hidden = true;
      dock.innerHTML =
        '<img class="mp-mascot" src="img/logo.svg" alt="" aria-hidden="true" />' +
        '<section class="mp-status" id="mpStatus">' +
          '<div class="mp-status-text">' +
            '<span class="mp-dot"></span>' +
            '<b id="mpStateTitle">MochiPilot</b>' +
            '<span id="mpStateDetail">Ready</span>' +
          '</div>' +
          '<button type="button" class="mp-pill-btn" id="mpOpenChat">Open Mochi</button>' +
        '</section>' +
        '<section class="mp-settings" id="mpSettings" hidden aria-label="MochiPilot settings"></section>' +
        '<form class="mp-island" id="mpForm">' +
          '<textarea id="mpPrompt" rows="1" maxlength="4000" placeholder="What do you want to work on?" aria-label="MochiPilot instruction"></textarea>' +
          '<button type="button" class="mp-icon" id="mpSettingsBtn" title="Scopes & engine settings" aria-label="Settings" aria-expanded="false">' +
            '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .34 1.87l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06A1.7 1.7 0 0 0 15 19.4a1.7 1.7 0 0 0-1 .6 1.7 1.7 0 0 0-.4 1.1V21a2 2 0 1 1-4 0v-.09A1.7 1.7 0 0 0 8.6 19.4a1.7 1.7 0 0 0-1.87.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.7 1.7 0 0 0 4.6 15a1.7 1.7 0 0 0-.6-1 1.7 1.7 0 0 0-1.1-.4H3a2 2 0 1 1 0-4h.09A1.7 1.7 0 0 0 4.6 8.6a1.7 1.7 0 0 0-.34-1.87l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.7 1.7 0 0 0 9 4.6a1.7 1.7 0 0 0 1-.6 1.7 1.7 0 0 0 .4-1.1V3a2 2 0 1 1 4 0v.09a1.7 1.7 0 0 0 .6 1.51 1.7 1.7 0 0 0 1.87-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.7 1.7 0 0 0 19.4 9c.14.38.4.7.73.91.33.21.7.32 1.08.32H21a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.51.77Z"/></svg>' +
          '</button>' +
          '<button type="button" class="mp-icon" id="mpMicBtn" title="Voice input" aria-label="Voice input">' +
            '<svg viewBox="0 0 24 24"><rect x="9" y="3" width="6" height="13" rx="3"/><path d="M5 11v2a7 7 0 0 0 14 0v-2M12 20v2M9 22h6"/></svg>' +
          '</button>' +
          '<button type="submit" class="mp-icon mp-send" id="mpSendBtn" title="Send instruction" aria-label="Send" disabled>' +
            '<svg viewBox="0 0 24 24"><path d="M12 19V5m-6 6 6-6 6 6"/></svg>' +
          '</button>' +
          '<button type="button" class="mp-icon mp-stop" id="mpStopBtn" title="Stop agent" aria-label="Stop" hidden>' +
            '<svg viewBox="0 0 24 24"><rect x="7" y="7" width="10" height="10" rx="2"/></svg>' +
          '</button>' +
          '<button type="button" class="mp-icon" id="mpCloseBtn" title="Close MochiPilot (Esc)" aria-label="Close">' +
            '<svg viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></svg>' +
          '</button>' +
        '</form>';
      document.body.appendChild(dock);
      this.dock = dock;
      this.els = {
        prompt: dock.querySelector('#mpPrompt'),
        send: dock.querySelector('#mpSendBtn'),
        stop: dock.querySelector('#mpStopBtn'),
        settings: dock.querySelector('#mpSettings'),
        settingsBtn: dock.querySelector('#mpSettingsBtn'),
        statusTitle: dock.querySelector('#mpStateTitle'),
        statusDetail: dock.querySelector('#mpStateDetail'),
        openChat: dock.querySelector('#mpOpenChat'),
        form: dock.querySelector('#mpForm'),
        mic: dock.querySelector('#mpMicBtn'),
        close: dock.querySelector('#mpCloseBtn')
      };
      this.bindEvents();
    }
    window.addEventListener('keydown', e => {
      if (e.metaKey && e.shiftKey && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        send({ op: 'pilotToggle' });
      } else if (e.key === 'Escape' && this.state.active && !document.getElementById('ideModalScrim') && !document.getElementById('idePaletteScrim')) {
        if (this.settingsOpen) {
          this.settingsOpen = false;
          this.syncSettingsPop();
          this.els.settingsBtn?.focus();
        } else {
          send({ op: 'pilotToggle' });
        }
      }
    });
    send({ op: 'pilotStatus' });
  },
  bindEvents() {
    const { prompt, form, settingsBtn, mic, stop, close, openChat } = this.els;
    const syncSend = () => {
      const running = Boolean(window.__agentRunning);
      this.els.send.disabled = !prompt.value.trim() || running;
      this.els.send.hidden = running;
      this.els.stop.hidden = !running;
      prompt.style.height = 'auto';
      prompt.style.height = Math.min(84, Math.max(38, prompt.scrollHeight)) + 'px';
    };
    const submit = () => {
      const text = prompt.value.trim();
      if (!text || window.__agentRunning) return;
      send({
        op: 'agentChat',
        questionId: typeof pendingQuestionId !== 'undefined' ? pendingQuestionId : null,
        text,
        model: typeof chosenModel === 'string' ? chosenModel : '',
        image: ''
      });
      prompt.value = '';
      if (this.settingsOpen) {
        this.settingsOpen = false;
        this.syncSettingsPop();
      }
      syncSend();
    };
    prompt.addEventListener('input', syncSend);
    prompt.addEventListener('keydown', e => {
      if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
        e.preventDefault();
        submit();
      }
    });
    form.addEventListener('submit', e => { e.preventDefault(); submit(); });
    settingsBtn.onclick = () => {
      this.settingsOpen = !this.settingsOpen;
      this.syncSettingsPop();
    };
    mic.onclick = () => {
      const nativeMic = document.getElementById('voiceMic');
      if (nativeMic) nativeMic.click();
    };
    stop.onclick = () => send({ op: 'agentStop' });
    close.onclick = () => send({ op: 'pilotToggle' });
    openChat.onclick = () => {
      if (window.plPane) window.plPane('agent');
      document.getElementById('prompt')?.focus();
    };
    setInterval(() => {
      if (this.state.active) this.syncStatus();
    }, 600);
  },
  syncSettingsPop() {
    if (!this.els.settings) return;
    this.els.settings.hidden = !this.settingsOpen;
    this.els.settingsBtn?.setAttribute('aria-expanded', String(this.settingsOpen));
  },
  syncStatus() {
    const running = Boolean(window.__agentRunning);
    const activeScopes = PILOT_SCOPES.filter(([k]) => this.state.scopes[k]).length;
    const accOk = Boolean(this.state.accessibility);
    const scrOk = Boolean(this.state.screenRecording);
    this.dock.dataset.phase = running ? 'working' : ((!accOk || !scrOk) ? 'attention' : 'idle');
    this.els.statusTitle.textContent = running ? 'Working…' : 'MochiPilot';
    const rawStatus = document.getElementById('agentState')?.textContent?.trim() || '';
    this.els.statusDetail.textContent = running
      ? (rawStatus || 'Executing instructions…')
      : ((!accOk || !scrOk) ? 'Permission needed · open settings' : activeScopes + ' scopes active · ' + (this.state.browserBackend || 'integrated'));
    this.els.send.disabled = !this.els.prompt.value.trim() || running;
    this.els.send.hidden = running;
    this.els.stop.hidden = !running;
  },
  render(payload) {
    const wasActive = Boolean(this.state.active);
    this.state = {
      ...this.state,
      ...payload,
      scopes: { ...this.state.scopes, ...(payload.scopes || {}) }
    };
    const active = Boolean(this.state.active);
    if (this.btn) {
      this.btn.classList.toggle('on', active);
      this.btn.setAttribute('aria-pressed', String(active));
    }
    if (this.railBtn) {
      this.railBtn.classList.toggle('on', active);
      this.railBtn.setAttribute('aria-pressed', String(active));
    }
    if (!this.dock) return;
    this.dock.hidden = !this.state.active;
    if (!this.state.active) {
      this.settingsOpen = false;
      this.syncSettingsPop();
      return;
    }
    const accOk = Boolean(this.state.accessibility);
    const scrOk = Boolean(this.state.screenRecording);
    const pop = this.els.settings;
    pop.replaceChildren();

    const scopeRow = pgEl('div', 'mp-set-row');
    PILOT_SCOPES.forEach(([key, label]) => {
      const on = Boolean(this.state.scopes[key]);
      const chip = pgEl('button', 'mp-chip' + (on ? ' on' : ''), label);
      chip.type = 'button';
      chip.onclick = () => send({ op: 'pilotScope', [key]: !on });
      scopeRow.append(chip);
    });

    const engineRow = pgEl('div', 'mp-set-row');
    const engine = pgEl('select', 'mp-select');
    engine.replaceChildren(...PILOT_BACKENDS.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    engine.value = this.state.browserBackend || 'integrated';
    engine.onchange = () => send({ op: 'browserBackendSave', backend: engine.value });
    engineRow.append(engine);

    const permRow = pgEl('div', 'mp-set-row mp-perms');
    permRow.append(
      pgBadge(accOk ? 'Accessibility: OK' : 'Accessibility: Grant', accOk ? 'ok' : 'warn'),
      pgBadge(scrOk ? 'Screen: OK' : 'Screen: Grant', scrOk ? 'ok' : 'warn')
    );
    if (!accOk) {
      const b = pgEl('button', 'mp-pill-btn', 'Enable Accessibility');
      b.type = 'button';
      b.onclick = () => send({ op: 'pilotOpenPrivacy', pane: 'accessibility' });
      permRow.append(b);
    }
    if (!scrOk) {
      const b = pgEl('button', 'mp-pill-btn', 'Enable Screen');
      b.type = 'button';
      b.onclick = () => send({ op: 'pilotOpenPrivacy', pane: 'screen' });
      permRow.append(b);
    }

    pop.append(scopeRow, engineRow, permRow);
    this.syncSettingsPop();
    this.syncStatus();
    if (!wasActive) {
      setTimeout(() => this.els.prompt?.focus(), 40);
    }
  }
};

window.pilotRender = payload => { if (payload) MOCHI_PILOT.render(payload); };
document.addEventListener('DOMContentLoaded', () => MOCHI_PILOT.mount());
