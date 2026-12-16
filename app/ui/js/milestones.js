const MILESTONE_STYLES = {
  done: { icon: '✓', color: '#5fd38a' },
  in_progress: { icon: '●', color: '#4c9aff' },
  failed: { icon: '✕', color: '#ff6b6b' }
};
const MILESTONE_PENDING_STYLE = { icon: '○', color: 'var(--dim)' };
const FIRST_JOB_CYCLE = 1;

function milestoneRow(m) {
  const style = MILESTONE_STYLES[m.status] || MILESTONE_PENDING_STYLE;
  const row = document.createElement('div');
  row.style.cssText = 'display:flex;gap:6px;align-items:flex-start;line-height:1.35';
  const ic = document.createElement('span');
  ic.textContent = style.icon;
  ic.style.cssText = 'color:' + style.color + ';font-weight:700;flex-shrink:0';
  const tx = document.createElement('span');
  tx.textContent = m.title + (m.note ? ' — ' + m.note : '');
  tx.style.cssText = m.status === 'done' ? 'color:var(--dim);text-decoration:line-through' : 'color:var(--fg)';
  row.appendChild(ic);
  row.appendChild(tx);
  return row;
}

function renderMilestones(milestones, cycle) {
  const mBox = document.getElementById('milestoneBox');
  const mHead = document.getElementById('milestoneHead');
  const mList = document.getElementById('milestoneList');
  if (!mBox || !mHead || !mList) return;
  const ms = Array.isArray(milestones) ? milestones.filter(Boolean) : [];
  if (ms.length === 0) {
    mBox.hidden = true;
    return;
  }
  const doneCount = ms.filter(x => x.status === 'done').length;
  const jobTag = (cycle && cycle > FIRST_JOB_CYCLE) ? (' · Job #' + cycle) : '';
  mHead.textContent = 'Milestones · ' + doneCount + '/' + ms.length + jobTag;
  mList.replaceChildren(...ms.map(milestoneRow));
  mBox.hidden = false;
}
