const GOALS_COLUMNS = [
  { id: 'todo', label: 'Rencana' },
  { id: 'doing', label: 'In progress' },
  { id: 'done', label: 'Done' },
  { id: 'blocked', label: 'Terhambat' }
];
const GOALS_DRAG_TYPE = 'text/plain';
const GOALS_STATUS_LABELS = { completed: 'Completed', archived: 'Archived' };
const GOALS_TITLE_REQUIRED = 'Enter a goal title first.';
const GOALS_CARD_TITLE_REQUIRED = 'Enter a card title first.';
const GOALS_REMOVE_BODY = 'This goal and all its cards will be permanently deleted.';

const GOALS_PAGE = {
  name: 'goals',
  group: 'automation',
  icon: 'kanban',
  title: 'Goals',
  description: 'Task board grouped by goal. Drag cards or use buttons to move them.',
  goals: [],
  formOpen: false,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('New goal', 'primary small', () => {
      this.formOpen = !this.formOpen;
      this.render();
    }, 'plus'));
  },
  open() { send({ op: 'listGoals' }); },
  render() {
    const blocks = [];
    if (this.formOpen) blocks.push(goalsCreateForm());
    if (this.goals.length) blocks.push(...this.goals.map(goalsBoard));
    else if (!this.formOpen) blocks.push(pgEmpty('No goals yet', 'Create your first goal, then break it into task cards.', 'kanban'));
    this.view.body.replaceChildren(...blocks);
  }
};

function goalsCreateForm() {
  const title = pgInput('text', 'Example: Launch new feature');
  const description = autoTextarea('Describe the goal (optional)');
  const card = pgCard('New goal', 'Write down the objective, then add task cards.');
  card.append(autoForm([pgField('Title', title), pgField('Description', description)], 'Create goal', () => {
    if (!title.value.trim()) return pgToast(GOALS_TITLE_REQUIRED, 'danger');
    send({ op: 'createGoal', title: title.value.trim(), description: description.value.trim() });
    GOALS_PAGE.formOpen = false;
  }));
  return card;
}

function goalsCardsIn(goal, columnId) {
  return goal.cards.filter(card => card.column === columnId);
}

function goalsMoveButtons(goal, card) {
  const row = pgEl('div', 'goals-move');
  GOALS_COLUMNS.filter(column => column.id !== card.column).forEach(column => {
    row.append(pgButton(column.label, 'ghost small', () => {
      send({ op: 'moveGoalCard', goal_id: goal.id, card_id: card.id, column: column.id });
    }));
  });
  return row;
}

function goalsCardNode(goal, card) {
  const node = pgEl('div', 'goals-card');
  node.draggable = true;
  node.ondragstart = event => {
    event.dataTransfer.setData(GOALS_DRAG_TYPE, JSON.stringify({ goalId: goal.id, cardId: card.id }));
  };
  node.append(pgEl('b', 'goals-card-title', card.title));
  if (card.detail) node.append(pgEl('span', 'pg-meta', card.detail));
  node.append(goalsMoveButtons(goal, card));
  return node;
}

function goalsDropTarget(goal, column, zone) {
  zone.ondragover = event => {
    event.preventDefault();
    zone.classList.add('over');
  };
  zone.ondragleave = () => zone.classList.remove('over');
  zone.ondrop = event => {
    event.preventDefault();
    zone.classList.remove('over');
    const dragged = JSON.parse(event.dataTransfer.getData(GOALS_DRAG_TYPE) || '{}');
    if (dragged.goalId !== goal.id) return;
    send({ op: 'moveGoalCard', goal_id: goal.id, card_id: dragged.cardId, column: column.id });
  };
}

function goalsColumnNode(goal, column) {
  const zone = pgEl('div', 'goals-col');
  const cards = goalsCardsIn(goal, column.id);
  zone.append(pgSection(column.label, cards.length));
  cards.forEach(card => zone.append(goalsCardNode(goal, card)));
  goalsDropTarget(goal, column, zone);
  return zone;
}

function goalsAddCardForm(goal) {
  const title = pgInput('text', 'New card title…');
  const form = pgEl('form', 'hb-add');
  const button = pgEl('button', 'pg-btn secondary', 'Add card');
  button.type = 'submit';
  form.append(title, button);
  form.onsubmit = event => {
    event.preventDefault();
    if (!title.value.trim()) return pgToast(GOALS_CARD_TITLE_REQUIRED, 'danger');
    send({ op: 'addGoalCard', goal_id: goal.id, title: title.value.trim(), detail: '' });
  };
  return form;
}

function goalsRemoveButton(goal) {
  return pgIconButton('trash', 'Delete goal', () => pgConfirm(
    'Delete goal ' + goal.title + '?',
    GOALS_REMOVE_BODY,
    'Delete',
    () => send({ op: 'removeGoal', goal_id: goal.id })
  ), 'danger');
}

function goalsBoard(goal) {
  const card = pgCard(goal.title, goal.description);
  const finished = goalsCardsIn(goal, 'done').length;
  const head = pgEl('div', 'goals-meta');
  const complete = finished > 0 && finished === goal.cards.length;
  head.append(pgBadge(finished + '/' + goal.cards.length + ' done', complete ? 'ok' : 'info'));
  if (GOALS_STATUS_LABELS[goal.status]) head.append(pgBadge(GOALS_STATUS_LABELS[goal.status], 'acc'));
  head.append(goalsRemoveButton(goal));
  const columns = pgEl('div', 'goals-cols');
  columns.append(...GOALS_COLUMNS.map(column => goalsColumnNode(goal, column)));
  card.append(head, columns, goalsAddCardForm(goal));
  return card;
}

pgRegister(GOALS_PAGE);
pgListen('goals', payload => {
  autoReport(payload);
  if (payload && Array.isArray(payload.goals)) GOALS_PAGE.goals = payload.goals;
  GOALS_PAGE.render();
});
