const AUTO_TOAST_ERROR = 'danger';
const AUTO_TOAST_OK = 'ok';
const AUTO_FORM_CLASS = 'auto-form';

function autoSelect(options, initial) {
  const select = pgEl('select', 'pg-input');
  options.forEach(option => {
    const node = pgEl('option', '', option.label);
    node.value = option.value;
    select.append(node);
  });
  if (initial != null) select.value = initial;
  return select;
}

function autoTextarea(placeholder) {
  const area = pgEl('textarea', 'pg-input');
  area.placeholder = placeholder;
  return area;
}

function autoForm(fields, submitLabel, onSubmit) {
  const form = pgEl('form', AUTO_FORM_CLASS);
  fields.forEach(field => form.append(field));
  const actions = pgEl('div', 'pg-actions');
  const submit = pgEl('button', 'pg-btn primary', submitLabel);
  submit.type = 'submit';
  actions.append(submit);
  form.append(actions);
  form.onsubmit = event => {
    event.preventDefault();
    onSubmit();
  };
  return form;
}

function autoReport(payload, successText) {
  if (payload && payload.ok === false) {
    pgToast(payload.error || 'Terjadi kesalahan.', AUTO_TOAST_ERROR);
    return;
  }
  if (successText) pgToast(successText, AUTO_TOAST_OK);
}

function autoWhen(seconds, fallback) {
  return seconds ? pgTime(seconds) : fallback;
}
