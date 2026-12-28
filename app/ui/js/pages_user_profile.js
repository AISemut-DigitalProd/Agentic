const USER_PROFILE_TIDIED = 'Profil sudah dirapikan.';
const USER_PROFILE_NOTHING_TO_TIDY = 'Profil masih kosong, tidak ada yang perlu dirapikan.';

const USER_PROFILE_PAGE = {
  name: 'userprofile',
  group: 'knowledge',
  icon: 'user',
  title: 'Profil pengguna',
  description: 'Yang agen ketahui tentang Anda. Lihat, hapus, atau rapikan kapan saja.',
  setup(view) {
    this.view = view;
    this.status = pgEl('div', 'pg-stack-list');
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildLearning(), this.status, this.list);
  },
  buildLearning() {
    const card = pgCard('Belajar otomatis', 'Bila aktif, agen mencatat situs dan format file favorit setelah dikunjungi 5 kali.');
    const toggle = pgToggle('Izinkan agen belajar dari kebiasaan', 'Mati secara bawaan. Data hanya disimpan di perangkat ini.', enabled => send({ op: 'userProfileLearning', enabled }));
    this.learning = toggle.input;
    card.append(toggle.row);
    return card;
  },
  tidyPending: false,
  open() { send({ op: 'userProfileList' }); }
};

function userProfileTidy() {
  USER_PROFILE_PAGE.tidyPending = true;
  send({ op: 'userProfileTidy' });
}

function userProfileReportTidy(result) {
  const pending = USER_PROFILE_PAGE.tidyPending;
  USER_PROFILE_PAGE.tidyPending = false;
  if (!pending || result?.ok === false) return;
  pgToast((result?.entries || []).length ? USER_PROFILE_TIDIED : USER_PROFILE_NOTHING_TO_TIDY, 'ok');
}

function userProfileRow(entry) {
  const remove = pgIconButton('trash', 'Hapus entri', () => pgConfirm(
    'Hapus entri ini?',
    entry.text,
    'Hapus',
    () => send({ op: 'userProfileDelete', index: entry.index })
  ), 'danger');
  return pgRow(entry.text, null, [remove], 'user');
}

function userProfileStatus(result) {
  const card = pgCard('Ukuran profil', result.sessionsSinceTidy + ' sesi sejak dirapikan terakhir.');
  const badge = result.tidyDue ? pgBadge('Perlu dirapikan', 'warn') : pgBadge('Rapi', 'ok');
  const actions = pgEl('div', 'pg-actions');
  actions.append(
    pgStat('Karakter', result.chars + ' / ' + result.budget),
    badge,
    pgButton('Rapikan sekarang', 'secondary', userProfileTidy, 'refresh'),
    pgButton('Hapus semua', 'ghost', () => pgConfirm(
      'Hapus seluruh profil?',
      'Semua entri profil terhapus dan tidak bisa dikembalikan.',
      'Hapus semua',
      () => send({ op: 'userProfileClear' })
    ), 'trash')
  );
  card.append(actions);
  return card;
}

function userProfileRender(result) {
  if (result?.ok === false) pgToast(String(result.error || 'Gagal memproses profil.'), 'danger');
  userProfileReportTidy(result);
  USER_PROFILE_PAGE.learning.checked = Boolean(result?.learning);
  USER_PROFILE_PAGE.status.replaceChildren(userProfileStatus(result));
  const entries = result?.entries || [];
  if (!entries.length) {
    USER_PROFILE_PAGE.list.replaceChildren(pgEmpty('Profil masih kosong', 'Agen belum menyimpan apa pun tentang Anda.', 'user'));
    return;
  }
  const card = pgCard('Entri profil');
  card.append(...entries.map(userProfileRow));
  USER_PROFILE_PAGE.list.replaceChildren(card);
}

pgRegister(USER_PROFILE_PAGE);
pgListen('userProfile', userProfileRender);
