const USER_PROFILE_TIDIED = 'Profile tidied.';
const USER_PROFILE_NOTHING_TO_TIDY = 'Profile is empty; nothing to tidy.';

const USER_PROFILE_PAGE = {
  name: 'userprofile',
  group: 'knowledge',
  icon: 'user',
  title: 'User profile',
  description: 'What the agent knows about you. View, delete, or tidy anytime.',
  setup(view) {
    this.view = view;
    this.status = pgEl('div', 'pg-stack-list');
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildLearning(), this.status, this.list);
  },
  buildLearning() {
    const card = pgCard('Automatic learning', 'When enabled, notes favorite sites and file formats after 5 visits.');
    const toggle = pgToggle('Allow habit learning', 'Off by default. Stored locally on this device only.', enabled => send({ op: 'userProfileLearning', enabled }));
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
  const remove = pgIconButton('trash', 'Delete entry', () => pgConfirm(
    'Delete this entry?',
    entry.text,
    'Delete',
    () => send({ op: 'userProfileDelete', index: entry.index })
  ), 'danger');
  return pgRow(entry.text, null, [remove], 'user');
}

function userProfileStatus(result) {
  const card = pgCard('Profile size', result.sessionsSinceTidy + ' session(s) since last tidy.');
  const badge = result.tidyDue ? pgBadge('Needs tidy', 'warn') : pgBadge('Tidy', 'ok');
  const actions = pgEl('div', 'pg-actions');
  actions.append(
    pgStat('Karakter', result.chars + ' / ' + result.budget),
    badge,
    pgButton('Tidy now', 'secondary', userProfileTidy, 'refresh'),
    pgButton('Delete all', 'ghost', () => pgConfirm(
      'Delete entire profile?',
      'All profile entries will be permanently deleted.',
      'Delete all',
      () => send({ op: 'userProfileClear' })
    ), 'trash')
  );
  card.append(actions);
  return card;
}

function userProfileRender(result) {
  if (result?.ok === false) pgToast(String(result.error || 'Failed to update profile.'), 'danger');
  userProfileReportTidy(result);
  USER_PROFILE_PAGE.learning.checked = Boolean(result?.learning);
  USER_PROFILE_PAGE.status.replaceChildren(userProfileStatus(result));
  const entries = result?.entries || [];
  if (!entries.length) {
    USER_PROFILE_PAGE.list.replaceChildren(pgEmpty('Profile is empty', 'The agent has not saved anything about you yet.', 'user'));
    return;
  }
  const card = pgCard('Profile entries');
  card.append(...entries.map(userProfileRow));
  USER_PROFILE_PAGE.list.replaceChildren(card);
}

pgRegister(USER_PROFILE_PAGE);
pgListen('userProfile', userProfileRender);
