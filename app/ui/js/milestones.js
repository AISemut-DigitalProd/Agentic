const MILESTONE_ICONS = {
  done: '✓',
  in_progress: '●',
  failed: '✕'
};
const MILESTONE_PENDING_ICON = '○';
const FIRST_JOB_CYCLE = 1;

function milestoneRow(m) {
  const row = document.createElement('div');
  row.className = 'ms-row';
  const ic = document.createElement('span');
  ic.className = 'ms-icon ms-' + m.status;
  ic.textContent = MILESTONE_ICONS[m.status] || MILESTONE_PENDING_ICON;
  const tx = document.createElement('span');
  tx.className = 'ms-text ms-' + m.status;
  tx.textContent = m.title + (m.note ? ' — ' + m.note : '');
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
