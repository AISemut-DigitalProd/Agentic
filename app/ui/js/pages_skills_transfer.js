const SKILLS_TRANSFER_BYTES_PER_KIB = 1024;
const SKILLS_TRANSFER_EXPORT_HINT = 'Destination folder. Each skill is saved in a subfolder with SKILL.md; secrets, emails, phones, and home paths are redacted.';

const SKILLS_TRANSFER = {
  candidates: [],
  toggles: [],
  importBox: null,
  exportInput: null,
  exportBox: null
};

function skillsTransferSetExportDir(dir) {
  if (SKILLS_TRANSFER.exportInput && !SKILLS_TRANSFER.exportInput.value) SKILLS_TRANSFER.exportInput.value = dir;
}

function skillsTransferImportCard() {
  const card = pgCard('Import from other agents', 'Scan skills from other agents, review, and pick which to import. Duplicate names are skipped.');
  SKILLS_TRANSFER.importBox = pgEl('div', 'pg-stack-list');
  const actions = pgEl('div', 'pg-actions');
  actions.append(pgButton('Scan skills', 'secondary', () => send({ op: 'skillsScan' }), 'search'));
  card.append(actions, SKILLS_TRANSFER.importBox);
  return card;
}

function skillsTransferExportCard() {
  const card = pgCard('Export skills', 'Save all skills as shareable SKILL.md folders.');
  SKILLS_TRANSFER.exportInput = pgInput('text', 'Destination folder');
  SKILLS_TRANSFER.exportBox = pgEl('div', 'pg-stack-list');
  const actions = pgEl('div', 'pg-actions');
  actions.append(pgButton('Export all', 'primary', () => skillsTransferExport(null), 'upload'));
  card.append(
    pgField('Destination folder', SKILLS_TRANSFER.exportInput, SKILLS_TRANSFER_EXPORT_HINT),
    actions,
    SKILLS_TRANSFER.exportBox
  );
  return card;
}

function skillsTransferExport(name) {
  const out = SKILLS_TRANSFER.exportInput.value.trim();
  if (!out) return pgToast('Enter a destination folder first.', 'danger');
  send({ op: 'skillsExport', out, name });
}

function skillsTransferSize(bytes) {
  return Math.max(1, Math.round(bytes / SKILLS_TRANSFER_BYTES_PER_KIB)) + ' KiB';
}

function skillsTransferSelected() {
  return SKILLS_TRANSFER.candidates
    .filter((_, index) => SKILLS_TRANSFER.toggles[index].input.checked)
    .map(candidate => ({ agent: candidate.agent, name: candidate.name }));
}

function skillsTransferConfirmImport() {
  const choices = skillsTransferSelected();
  if (!choices.length) return pgToast('Select at least one skill.', 'danger');
  pgConfirm('Import skills?', choices.length + ' skill(s) will be added and marked as imported.', 'Import', () => send({ op: 'skillsImport', choices }), 'primary');
}

function skillsTransferReview() {
  SKILLS_TRANSFER.toggles = SKILLS_TRANSFER.candidates.map(candidate => pgToggle(candidate.agent + ' / ' + candidate.name, skillsTransferSize(candidate.bytes)));
  const selectAll = pgButton('Select all', 'ghost small', () => SKILLS_TRANSFER.toggles.forEach(toggle => { toggle.input.checked = true; }), 'check');
  const submit = pgButton('Import selected', 'primary', skillsTransferConfirmImport, 'download');
  SKILLS_TRANSFER.importBox.replaceChildren(...SKILLS_TRANSFER.toggles.map(toggle => toggle.row), selectAll, submit);
}

function skillsTransferRenderScanned(payload) {
  SKILLS_TRANSFER.candidates = Array.isArray(payload?.candidates) ? payload.candidates : [];
  if (!SKILLS_TRANSFER.candidates.length) {
    SKILLS_TRANSFER.importBox.replaceChildren(pgEmpty('No skills found', 'No skills were found in other agents.', 'search'));
    return;
  }
  skillsTransferReview();
}

function skillsTransferResultRow(title, names, tone) {
  return pgRow(title, names.join(', ') || '-', [pgBadge(String(names.length), tone)]);
}

function skillsTransferResultRows(rows) {
  return rows.filter(([, names, , always]) => always || names.length).map(([title, names, tone]) => skillsTransferResultRow(title, names, tone));
}

function skillsTransferRenderImported(payload) {
  if (!payload || payload.ok === false) {
    SKILLS_TRANSFER.importBox.replaceChildren(pgEl('div', 'pg-status pg-error', 'Import failed.'));
    return;
  }
  SKILLS_TRANSFER.importBox.replaceChildren(...skillsTransferResultRows([
    ['Imported', payload.imported, 'ok', true],
    ['Skipped (existing name)', payload.conflicts, 'info'],
    ['Failed', payload.failed, 'danger']
  ]));
  SKILLS_PAGE.open();
}

function skillsTransferRenderExported(payload) {
  if (!payload || payload.ok === false) {
    SKILLS_TRANSFER.exportBox.replaceChildren(pgEl('div', 'pg-status pg-error', String(payload?.error ?? 'Export failed.')));
    return;
  }
  SKILLS_TRANSFER.exportBox.replaceChildren(...skillsTransferResultRows([
    ['Exported to ' + payload.folder, payload.exported, 'ok', true],
    ['Failed', payload.failed, 'danger']
  ]));
}

pgListen('skillsScanned', skillsTransferRenderScanned);
pgListen('skillsImported', skillsTransferRenderImported);
pgListen('skillsExported', skillsTransferRenderExported);
