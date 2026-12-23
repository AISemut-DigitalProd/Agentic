const MILESTONE_ICONS = {
  done: CHAT_ICONS.check,
  in_progress: CHAT_ICONS.spinner,
  failed: CHAT_ICONS.cross
};
const FIRST_JOB_CYCLE = 1;

function milestoneRow(m) {
  const row = document.createElement('div');
  row.className = 'ms-row ms-' + m.status;
  const icon = document.createElement('span');
  icon.className = 'ms-icon';
  icon.innerHTML = MILESTONE_ICONS[m.status] || CHAT_ICONS.circle;
  const text = document.createElement('span');
  text.className = 'ms-text';
  text.textContent = m.title + (m.note ? ' — ' + m.note : '');
  row.append(icon, text);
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
  const jobTag = (cycle && cycle > FIRST_JOB_CYCLE) ? (' · Pekerjaan #' + cycle) : '';
  mHead.textContent = 'Tonggak · ' + doneCount + '/' + ms.length + jobTag;
  mList.replaceChildren(...ms.map(milestoneRow));
  mBox.hidden = false;
}
