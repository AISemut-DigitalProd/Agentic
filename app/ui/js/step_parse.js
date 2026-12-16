const STEP_PILL_MAX_CHARS = 76;
const STEP_PILL_CUT_CHARS = 74;

function setStepPill(out, text) {
  if (text.length > STEP_PILL_MAX_CHARS) {
    out.pill = text.slice(0, STEP_PILL_CUT_CHARS) + '…';
    out.raw = text;
  } else {
    out.pill = text;
  }
}

function parseAgentStepLine(rawLine) {
  const s = String(rawLine || '').trim();
  const out = { kind: 'term', icon: 'term', verb: '', desc: '', pill: '', badge: '', diffAdd: '', diffDel: '', raw: '' };
  const diffM = s.match(/(\+\d+)\s+(-\d+)/);
  if (diffM) { out.diffAdd = diffM[1]; out.diffDel = diffM[2]; }
  if (s.startsWith('💭 ')) {
    out.kind = 'think'; out.icon = 'think'; out.verb = 'Analyzing'; out.desc = s.slice(2).trim();
  } else if (s.startsWith('📝 Note:')) {
    out.kind = 'note'; out.icon = 'note'; out.verb = 'Saved note'; out.desc = s.slice(8).trim();
  } else if (s.startsWith('🔎 memory_search')) {
    out.kind = 'search'; out.icon = 'search'; out.verb = 'Search memory';
    const rest = s.replace(/^🔎\s*memory_search\s*/, '');
    const parts = rest.split('→');
    out.pill = (parts[0] || '').replace(/[“”"]/g, '').trim();
    if (parts[1]) out.desc = parts[1].trim();
  } else if (s.startsWith('🔎 ')) {
    out.kind = 'search'; out.icon = 'search'; out.verb = 'Verifying'; out.desc = s.slice(2).trim();
  } else if (s.startsWith('→ navigate ')) {
    out.kind = 'browser'; out.icon = 'browser'; out.verb = 'Opened'; out.badge = 'Browser'; out.pill = s.slice(11).trim();
  } else if (s === '→ back') {
    out.kind = 'browser'; out.icon = 'browser'; out.verb = 'Navigated back'; out.badge = 'Browser';
  } else if (s.startsWith('→ ')) {
    const rest = s.slice(2).trim();
    const sp = rest.indexOf(' ');
    const act = sp > 0 ? rest.slice(0, sp) : rest;
    const arg = sp > 0 ? rest.slice(sp + 1).trim() : '';
    const map = {
      click: ['Clicked', 'browser'],
      type: ['Typed', 'edit'],
      press: ['Pressed', 'term'],
      scroll: ['Scrolled', 'browser'],
      wait: ['Waiting', 'think'],
      extract: ['Extracted', 'search'],
      read_page: ['Inspecting', 'think'],
      inspect_visual: ['Inspecting visual', 'think'],
      batch: ['Ran batch', 'term'],
      open_tab: ['Opened tab', 'browser'],
      switch_tab: ['Switched tab', 'browser'],
      close_tab: ['Closed tab', 'browser'],
      assert: ['Verified', 'ok'],
      eval: ['Ran script', 'term'],
      run_js: ['Ran script', 'term']
    };
    const m = map[act.toLowerCase()];
    if (m) {
      out.verb = m[0]; out.kind = m[1]; out.icon = m[1];
    } else {
      out.verb = 'Ran ' + act; out.kind = 'term'; out.icon = 'term';
    }
    if (arg) setStepPill(out, arg);
  } else if (s.startsWith('↳ ') || rawLine.startsWith('  ↳ ')) {
    const text = s.replace(/^↳\s*/, '');
    out.kind = 'term'; out.icon = 'term'; out.verb = 'Output';
    setStepPill(out, text);
  } else if (s.startsWith('🔌 mcp ')) {
    out.kind = 'plug'; out.icon = 'plug'; out.verb = 'Calling MCP'; out.pill = s.slice(7).trim();
  } else if (s.startsWith('📑 ') || s.startsWith('🪟 ')) {
    out.kind = 'browser'; out.icon = 'browser'; out.verb = 'Browser'; out.badge = 'Browser'; out.desc = s.slice(2).trim();
  } else if (s.startsWith('Rust helper:')) {
    out.kind = 'term'; out.icon = 'term'; out.verb = 'Rust helper'; out.pill = s.slice(12).trim();
  } else if (s.startsWith('🤝 ')) {
    out.kind = 'plug'; out.icon = 'plug'; out.verb = 'Sub-agent'; out.desc = s.slice(2).trim();
  } else if (s.startsWith('✔ ')) {
    out.kind = 'ok'; out.icon = 'ok'; out.verb = 'Completed'; out.desc = s.slice(2).trim();
  } else if (s.startsWith('✕ ') || s.startsWith('■ ') || /error:|failed/i.test(s)) {
    out.kind = 'err'; out.icon = 'err'; out.verb = s.startsWith('■ ') ? 'Stopped' : 'Failed';
    out.desc = s.replace(/^[✕■]\s*/, '');
  } else if (s.startsWith('⏸ ') || s.startsWith('⚠ ') || s.startsWith('⏱ ') || s.startsWith('↻ ')) {
    out.kind = 'warn'; out.icon = 'warn';
    out.verb = s.startsWith('⏸ ') ? 'Paused' : s.startsWith('↻ ') ? 'Retrying' : s.startsWith('⏱ ') ? 'Budget' : 'Warning';
    out.desc = s.slice(2).trim();
  } else if (s.startsWith('💡 ') || s.startsWith('ℹ ')) {
    out.kind = 'note'; out.icon = 'note'; out.verb = s.startsWith('💡 ') ? 'Tip' : 'Info'; out.desc = s.slice(2).trim();
  } else if (s.startsWith('🤖 ')) {
    out.kind = 'think'; out.icon = 'think'; out.verb = 'Model'; out.desc = s.slice(2).trim();
  } else {
    out.kind = 'term'; out.icon = 'term'; out.desc = s;
  }
  return out;
}
