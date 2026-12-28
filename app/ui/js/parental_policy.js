const PARENTAL_CATEGORIES = [
  ['adult', 'Dewasa'], ['gambling', 'Judi'], ['violence', 'Kekerasan'], ['drugs', 'Narkoba'],
  ['dating', 'Kencan'], ['social_media', 'Media sosial'], ['games', 'Game']
];
const PARENTAL_MINUTES_PER_HOUR = 60;
const PARENTAL_TIME_PAD = 2;

function parentalTime(minute) {
  if (minute == null) return '';
  const hours = Math.floor(minute / PARENTAL_MINUTES_PER_HOUR);
  const rest = minute % PARENTAL_MINUTES_PER_HOUR;
  return String(hours).padStart(PARENTAL_TIME_PAD, '0') + ':' + String(rest).padStart(PARENTAL_TIME_PAD, '0');
}

function parentalMinute(value) {
  if (!value) return null;
  const [hours, minutes] = value.split(':').map(Number);
  return hours * PARENTAL_MINUTES_PER_HOUR + minutes;
}

function parentalLines(value) {
  return value.split(/[\n,]/).map(item => item.trim()).filter(Boolean);
}

function parentalTextarea(values, placeholder) {
  const area = pgEl('textarea', 'pg-input');
  area.placeholder = placeholder;
  area.value = (values || []).join('\n');
  return area;
}

function parentalCategoryChecks(blocked) {
  const box = pgEl('div', 'parental-cats');
  const inputs = PARENTAL_CATEGORIES.map(([id, label]) => {
    const row = pgEl('label', 'parental-cat');
    const input = pgEl('input');
    input.type = 'checkbox';
    input.value = id;
    input.checked = (blocked || []).includes(id);
    row.append(input, pgEl('span', '', label));
    box.append(row);
    return input;
  });
  return { box, inputs };
}

function parentalPolicyCard(policy) {
  const filter = policy.filter || {};
  const limits = policy.limits || {};
  const bedtime = limits.bedtime || {};
  const card = pgCard('Kebijakan', 'Berlaku saat mode anak aktif.');
  const name = pgInput('text', 'Nama anak', policy.child_name || '');
  const age = pgInput('number', 'Usia', policy.child_age ?? '');
  const study = pgToggle('Mode belajar', 'Agent membimbing anak belajar, bukan memberi jawaban jadi.');
  study.input.checked = Boolean(policy.study_mode);
  const strict = pgToggle('Hanya situs yang diizinkan', 'Situs lain perlu izin orang tua dulu.');
  strict.input.checked = Boolean(filter.strict_allow_only);
  const cats = parentalCategoryChecks(filter.blocked_categories);
  const allow = parentalTextarea(filter.allow_hosts, 'satu domain per baris, misalnya wikipedia.org');
  const block = parentalTextarea(filter.block_hosts, 'domain yang selalu diblokir');
  const keywords = parentalTextarea(filter.block_keywords, 'kata yang diblokir');
  const daily = pgInput('number', 'Tanpa batas', limits.daily_minutes ?? '');
  const bedStart = pgInput('time', '', parentalTime(bedtime.start_minute));
  const bedEnd = pgInput('time', '', parentalTime(bedtime.end_minute));
  const identity = pgEl('div', 'pg-grid');
  identity.append(pgField('Nama anak', name), pgField('Usia', age));
  const time = pgEl('div', 'pg-grid');
  time.append(pgField('Batas harian (menit)', daily), pgField('Jam tidur mulai', bedStart), pgField('Jam tidur selesai', bedEnd));
  const hosts = pgEl('div', 'pg-grid');
  hosts.append(pgField('Situs diizinkan', allow), pgField('Situs diblokir', block), pgField('Kata diblokir', keywords));
  const save = pgButton('Simpan kebijakan', 'primary', () => send({
    op: 'parentalPolicySave',
    policy: {
      child_name: name.value.trim(),
      ...(age.value ? { child_age: Number(age.value) } : {}),
      study_mode: study.input.checked,
      filter: {
        blocked_categories: cats.inputs.filter(input => input.checked).map(input => input.value),
        allow_hosts: parentalLines(allow.value),
        block_hosts: parentalLines(block.value),
        block_keywords: parentalLines(keywords.value),
        strict_allow_only: strict.input.checked
      },
      limits: {
        daily_minutes: daily.value ? Number(daily.value) : null,
        bedtime: bedStart.value && bedEnd.value ? { start_minute: parentalMinute(bedStart.value), end_minute: parentalMinute(bedEnd.value) } : null,
        study_windows: limits.study_windows || []
      }
    }
  }), 'check');
  const actions = pgEl('div', 'pg-actions');
  actions.append(save);
  card.append(identity, study.row, pgField('Kategori diblokir', cats.box), strict.row, hosts, time, actions);
  return card;
}
