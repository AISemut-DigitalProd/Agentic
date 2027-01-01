const ORC_WORKFLOW_PRESETS = {
  audit: {
    name: 'Parallel Code & Security Audit',
    max_concurrency: 3,
    phases: [
      {
        name: 'Parallel Review',
        mode: 'parallel',
        tasks: [
          { id: 'sec', role: 'reviewer', prompt: 'List top 3 security risks and concrete fixes for a macOS Tauri + Rust agentic desktop app.' },
          { id: 'perf', role: 'analyst', prompt: 'List top 3 memory & CPU optimizations for running an AI IDE on an 8GB RAM MacBook M2.' }
        ]
      },
      {
        name: 'Action Plan',
        mode: 'sequence',
        tasks: [
          { id: 'plan', role: 'planner', prompt: 'Combine these into a prioritized 4-step sprint plan:\n{{sec}}\n\n{{perf}}' }
        ]
      }
    ],
    aggregate_prompt: 'Produce an executive summary table of priorities.'
  },
  research: {
    name: 'Multi-Angle Research Synthesis',
    max_concurrency: 3,
    phases: [
      {
        name: 'Fan-Out Perspectives',
        mode: 'parallel',
        tasks: [
          { id: 'arch', role: 'researcher', prompt: 'Compare local-first SQLite vs Markdown Vault memory architectures for multi-agent apps.' },
          { id: 'ux', role: 'analyst', prompt: 'Recommend UX patterns for visualising parallel AI subagents and swarm message boards.' }
        ]
      }
    ],
    aggregate_prompt: 'Synthesize both perspectives into 5 concrete recommendations.'
  }
};

function orcModelOpts(models) {
  return '<option value="">Auto (Active Pool)</option>' +
    (models || []).map(m => '<option value="' + escHtml(m) + '">' + escHtml(m) + '</option>').join('');
}

function orcRenderParallel(state) {
  const opts = orcModelOpts(state.models);
  const rows = state.draftTasks.map((t, idx) =>
    '<div class="orc-row" style="margin-bottom:6px">' +
      '<select data-pt-role="' + idx + '">' +
        ['researcher', 'coder', 'reviewer', 'tester', 'analyst'].map(r =>
          '<option value="' + r + '"' + (t.role === r ? ' selected' : '') + '>' + r + '</option>'
        ).join('') +
      '</select>' +
      '<select data-pt-model="' + idx + '">' + opts + '</select>' +
      '<input style="flex:1;min-width:180px" data-pt-goal="' + idx + '" value="' + escHtml(t.goal) + '" placeholder="Subagent goal..." />' +
      (state.draftTasks.length > 1 ? '<button class="btn sm" data-pt-del="' + idx + '">×</button>' : '') +
    '</div>'
  ).join('');
  const cards = (state.subagents || []).map(s => {
    const badge = s.state === 'done' ? 'ok' : s.state === 'error' ? 'danger' : 'acc';
    return '<div class="pg-card">' +
      '<div class="orc-row" style="justify-content:space-between">' +
        '<div><b>' + escHtml(s.id) + '</b> <span class="pg-badge info">' + escHtml(s.role) + '</span> ' +
          '<span class="pg-badge ' + badge + '">' + escHtml(s.state) + '</span></div>' +
        '<span class="pg-meta">' + escHtml(s.model || 'auto') + (s.duration_ms ? ' · ' + s.duration_ms + 'ms' : '') + '</span>' +
      '</div>' +
      '<div class="pg-meta">' + escHtml(s.goal) + '</div>' +
      (s.output ? '<pre class="pg-detail orc-pre">' + escHtml(s.output) + '</pre>' : '') +
    '</div>';
  }).join('');
  return '<div class="pg-card">' +
    '<div class="pg-card-head"><div class="pg-card-title">Launch Parallel Subagents (8GB RAM Safe Cap: 1–4)</div>' +
    '<div class="pg-card-desc">Fan out independent tasks concurrently using your 9Router / provider model pool.</div></div>' +
    rows +
    '<div class="orc-row">' +
      '<label class="pg-meta">Max Parallel:</label>' +
      '<select id="orc-max-conc">' + [1, 2, 3, 4].map(n => '<option value="' + n + '"' + (state.maxConc === n ? ' selected' : '') + '>' + n + '</option>').join('') + '</select>' +
      '<button class="btn sm" id="orc-add-task">+ Add Worker</button>' +
      '<button class="btn primary sm" id="orc-launch-parallel">Run Parallel Batch</button>' +
    '</div>' +
  '</div>' + (cards || '<div class="dl-empty"><b>No subagent runs yet</b><span>Launch a batch above or ask MochiAgent in Chat to use parallel_subagents.</span></div>');
}

function orcRenderWorkflow(state) {
  const runs = (state.workflows || []).map(wf => {
    const phasesHtml = (wf.phases || []).map((ph, idx) =>
      (idx > 0 ? '<div class="orc-arrow">↓</div>' : '') +
      '<div class="orc-phase">' +
        '<div class="orc-phase-head"><span>' + escHtml(ph.name) + '</span><span class="pg-badge acc">' + escHtml(ph.mode) + '</span></div>' +
        '<div class="orc-nodes">' + (ph.steps || []).map(st =>
          '<div class="orc-node ' + (st.ok ? 'ok' : 'err') + '">' +
            '<div class="orc-row" style="justify-content:space-between"><b>' + escHtml(st.id) + '</b><span class="pg-badge ' + (st.ok ? 'ok' : 'danger') + '">' + escHtml(st.role) + '</span></div>' +
            '<span class="pg-meta">' + escHtml(st.model || 'auto') + ' · ' + st.duration_ms + 'ms</span>' +
            '<pre class="orc-pre" style="max-height:110px;overflow:auto">' + escHtml(st.output) + '</pre>' +
          '</div>'
        ).join('') + '</div>' +
      '</div>'
    ).join('');
    return '<div class="pg-card">' +
      '<div class="orc-row" style="justify-content:space-between">' +
        '<div><b>' + escHtml(wf.name) + '</b> <span class="pg-badge ' + (wf.ok ? 'ok' : 'danger') + '">' + (wf.ok ? 'OK' : 'Partial') + '</span></div>' +
        '<span class="pg-meta">' + escHtml(wf.id) + ' · ' + wf.duration_ms + 'ms</span>' +
      '</div>' +
      '<div class="orc-dag">' + phasesHtml + '</div>' +
      '<div class="pg-section">Final Output</div><pre class="pg-detail orc-pre">' + escHtml(wf.final_output) + '</pre>' +
    '</div>';
  }).join('');
  return '<div class="pg-card">' +
    '<div class="pg-card-head"><div class="pg-card-title">DAG Workflow Pipeline (run_workflow)</div>' +
    '<div class="pg-card-desc">Compose parallel fan-out and sequential stages with {{step_id}} / {{prev}} piping and final aggregation.</div></div>' +
    '<div class="orc-row">' +
      '<button class="btn sm" data-wf-preset="audit">Preset: Code & Security Audit</button>' +
      '<button class="btn sm" data-wf-preset="research">Preset: Research Synthesis</button>' +
      '<button class="btn primary sm" id="orc-run-wf">Execute Workflow</button>' +
    '</div>' +
    '<textarea class="orc-ta" id="orc-wf-json">' + escHtml(state.workflowJson) + '</textarea>' +
  '</div>' + (runs || '<div class="dl-empty"><b>No workflow runs yet</b><span>Pick a preset or paste JSON above, or ask Chat to call run_workflow.</span></div>');
}

function orcRenderSwarm(state) {
  const sw = state.swarm || { title: '', members: [], messages: [] };
  const opts = orcModelOpts(state.models);
  const roster = (sw.members || []).map(m => {
    const cls = m.state === 'working' ? 'acc' : m.state === 'killed' ? 'danger' : 'ok';
    return '<div class="pg-item">' +
      '<div class="pg-item-text">' +
        '<div><b>@' + escHtml(m.name) + '</b> <span class="pg-badge info">' + escHtml(m.role) + '</span> ' +
          '<span class="pg-badge ' + cls + '">' + escHtml(m.state) + '</span></div>' +
        '<div class="pg-meta">' + escHtml(m.model || 'Auto model') + (m.brief ? ' · ' + escHtml(m.brief) : '') + '</div>' +
      '</div>' +
      (m.state !== 'killed' ? '<button class="btn sm" data-sw-kill="' + escHtml(m.name) + '">Kill</button>' : '') +
    '</div>';
  }).join('');
  const feed = (sw.messages || []).map(m =>
    '<div class="orc-msg">' +
      '<div class="orc-msg-head"><b>' + escHtml(m.from) + '</b>' +
        (m.to?.length ? '<span class="pg-badge acc">→ ' + escHtml(m.to.map(x => '@' + x).join(' ')) + '</span>' : '') +
      '</div>' +
      '<pre class="orc-pre">' + escHtml(m.body) + '</pre>' +
    '</div>'
  ).join('');
  return '<div class="pg-card">' +
    '<div class="orc-row" style="justify-content:space-between">' +
      '<div class="pg-card-title">Swarm Roster' + (sw.title ? ': ' + escHtml(sw.title) : '') + '</div>' +
      '<div class="orc-row"><input id="orc-sw-title" value="' + escHtml(sw.title || '') + '" placeholder="Swarm sprint title..." />' +
        '<button class="btn sm" id="orc-sw-set-title">Set Title</button>' +
        '<button class="btn sm" id="orc-sw-clear">Clear</button></div>' +
    '</div>' +
    '<div class="orc-row">' +
      '<input id="orc-sw-name" placeholder="name (e.g. coder-1)" style="width:140px" />' +
      '<select id="orc-sw-role"><option>planner</option><option>coder</option><option>reviewer</option><option>tester</option><option>researcher</option></select>' +
      '<select id="orc-sw-model">' + opts + '</select>' +
      '<input id="orc-sw-brief" placeholder="Initial assignment brief..." style="flex:1;min-width:180px" />' +
      '<button class="btn primary sm" id="orc-sw-add">+ Spawn Worker</button>' +
    '</div>' +
    (roster || '<div class="pg-meta">No workers spawned yet. Add a planner, coder, or reviewer above.</div>') +
  '</div>' +
  '<div class="pg-card">' +
    '<div class="pg-card-title">Shared Message Board (@mention wakes worker)</div>' +
    '<div class="orc-board">' + (feed || '<div class="pg-meta">Board is empty. Post a message with @worker-name to wake a specialist.</div>') + '</div>' +
    '<form class="orc-row" id="orc-sw-post-form">' +
      '<input id="orc-sw-msg" style="flex:1" placeholder="@coder-1 review the diff and propose tests..." />' +
      '<button class="btn primary sm" type="submit">Post & Wake</button>' +
    '</form>' +
  '</div>';
}
