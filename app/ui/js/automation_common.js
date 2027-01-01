const AUTO_TOAST_ERROR = 'danger';
const AUTO_TOAST_OK = 'ok';
const AUTO_FORM_CLASS = 'auto-form';
const AUTO_INVALID_FALLBACK = 'Please check the highlighted fields.';
const AUTO_INVALID_TEXTS = [
  ['valueMissing', 'This field is required.'],
  ['typeMismatch', 'Invalid format, e.g. URL must start with https://.'],
  ['badInput', 'Enter a number.'],
  ['rangeUnderflow', 'Value is too small.'],
  ['rangeOverflow', 'Value is too large.'],
  ['stepMismatch', 'Enter a whole number.']
];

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
  form.noValidate = true;
  form.onsubmit = event => {
    event.preventDefault();
    const invalid = form.querySelector(':invalid');
    if (invalid) return autoRejectField(invalid);
    onSubmit();
  };
  return form;
}

function autoRejectField(field) {
  const reason = AUTO_INVALID_TEXTS.find(([flag]) => field.validity[flag]);
  pgToast(reason ? reason[1] : AUTO_INVALID_FALLBACK, AUTO_TOAST_ERROR);
  field.focus();
}

function autoReport(payload, successText) {
  if (payload && payload.ok === false) {
    pgToast(payload.error || 'An error occurred.', AUTO_TOAST_ERROR);
    return;
  }
  if (successText) pgToast(successText, AUTO_TOAST_OK);
}

function autoWhen(seconds, fallback) {
  return seconds ? pgTime(seconds) : fallback;
}
