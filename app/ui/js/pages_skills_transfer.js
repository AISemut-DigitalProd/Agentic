const SKILLS_TRANSFER_BYTES_PER_KIB = 1024;
const SKILLS_TRANSFER_EXPORT_HINT = 'Folder tujuan. Setiap skill ditulis ke subfolder berisi SKILL.md; rahasia, email, nomor telepon, dan path rumah disamarkan.';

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
  const card = pgCard('Impor dari agen lain', 'Pindai skill di agen lain, tinjau daftarnya, lalu pilih yang ingin diimpor. Skill dengan nama sama dilewati.');
  SKILLS_TRANSFER.importBox = pgEl('div', 'pg-stack-list');
  card.append(pgButton('Pindai skill', 'secondary', () => send({ op: 'skillsScan' }), 'search'), SKILLS_TRANSFER.importBox);
  return card;
}

function skillsTransferExportCard() {
  const card = pgCard('Ekspor skill', 'Simpan semua skill sebagai folder SKILL.md yang bisa dibagikan.');
  SKILLS_TRANSFER.exportInput = pgInput('text', 'Folder tujuan');
  SKILLS_TRANSFER.exportBox = pgEl('div', 'pg-stack-list');
  card.append(
    pgField('Folder tujuan', SKILLS_TRANSFER.exportInput, SKILLS_TRANSFER_EXPORT_HINT),
    pgButton('Ekspor semua', 'primary', () => skillsTransferExport(null), 'upload'),
    SKILLS_TRANSFER.exportBox
  );
  return card;
}

function skillsTransferExport(name) {
  const out = SKILLS_TRANSFER.exportInput.value.trim();
  if (!out) return pgToast('Isi folder tujuan dulu.', 'danger');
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
  if (!choices.length) return pgToast('Pilih minimal satu skill.', 'danger');
  pgConfirm('Impor skill?', choices.length + ' skill ditambahkan ke pustaka dan ditandai sebagai diimpor.', 'Impor', () => send({ op: 'skillsImport', choices }), 'primary');
}

function skillsTransferReview() {
  SKILLS_TRANSFER.toggles = SKILLS_TRANSFER.candidates.map(candidate => pgToggle(candidate.agent + ' / ' + candidate.name, skillsTransferSize(candidate.bytes)));
  const selectAll = pgButton('Pilih semua', 'ghost small', () => SKILLS_TRANSFER.toggles.forEach(toggle => { toggle.input.checked = true; }), 'check');
  const submit = pgButton('Impor terpilih', 'primary', skillsTransferConfirmImport, 'download');
  SKILLS_TRANSFER.importBox.replaceChildren(...SKILLS_TRANSFER.toggles.map(toggle => toggle.row), selectAll, submit);
}

function skillsTransferRenderScanned(payload) {
  SKILLS_TRANSFER.candidates = Array.isArray(payload?.candidates) ? payload.candidates : [];
  if (!SKILLS_TRANSFER.candidates.length) {
    SKILLS_TRANSFER.importBox.replaceChildren(pgEmpty('Tidak ada skill ditemukan', 'Belum ada skill di agen lain.', 'search'));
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
    SKILLS_TRANSFER.importBox.replaceChildren(pgEl('div', 'pg-status pg-error', 'Impor gagal.'));
    return;
  }
  SKILLS_TRANSFER.importBox.replaceChildren(...skillsTransferResultRows([
    ['Berhasil diimpor', payload.imported, 'ok', true],
    ['Dilewati (nama sudah ada)', payload.conflicts, 'info'],
    ['Gagal', payload.failed, 'danger']
  ]));
  SKILLS_PAGE.open();
}

function skillsTransferRenderExported(payload) {
  if (!payload || payload.ok === false) {
    SKILLS_TRANSFER.exportBox.replaceChildren(pgEl('div', 'pg-status pg-error', String(payload?.error ?? 'Ekspor gagal.')));
    return;
  }
  SKILLS_TRANSFER.exportBox.replaceChildren(...skillsTransferResultRows([
    ['Diekspor ke ' + payload.folder, payload.exported, 'ok', true],
    ['Gagal', payload.failed, 'danger']
  ]));
}

pgListen('skillsScanned', skillsTransferRenderScanned);
pgListen('skillsImported', skillsTransferRenderImported);
pgListen('skillsExported', skillsTransferRenderExported);
