  const MAX_TEXT = 60;
  const MAX_CSS_DEPTH = 4;
  const PASSWORD = 'password';
  const INTERACTIVE_ROLES = { A: 'link', BUTTON: 'button', SELECT: 'combobox', TEXTAREA: 'textbox' };

  const cleanText = (text) => (text || '').replace(/\s+/g, ' ').trim().slice(0, MAX_TEXT);

  const roleOf = (element) => {
    const explicit = element.getAttribute('role');
    if (explicit) return explicit;
    if (element.tagName === 'INPUT') return element.type === 'submit' || element.type === 'button' ? 'button' : 'textbox';
    return INTERACTIVE_ROLES[element.tagName] || '';
  };

  const labelOf = (element) => {
    const aria = element.getAttribute('aria-label');
    if (aria) return cleanText(aria);
    if (element.labels && element.labels[0]) return cleanText(element.labels[0].textContent);
    if (element.type === 'submit' && element.value) return cleanText(element.value);
    return cleanText(element.placeholder || element.textContent);
  };

  const cssPath = (element) => {
    const parts = [];
    let node = element;
    while (node && node.nodeType === 1 && parts.length < MAX_CSS_DEPTH) {
      const tag = node.tagName.toLowerCase();
      const siblings = node.parentElement
        ? Array.from(node.parentElement.children).filter((child) => child.tagName === node.tagName)
        : [];
      const index = siblings.length > 1 ? `:nth-of-type(${siblings.indexOf(node) + 1})` : '';
      parts.unshift(tag + index);
      if (node.id) break;
      node = node.parentElement;
    }
    return parts.join(' > ');
  };

  const selectorsFor = (element) => {
    const found = [];
    const add = (kind, value) => {
      if (value) found.push({ kind, value });
    };
    add('id', element.id);
    add('name', element.getAttribute('name'));
    add('aria-label', element.getAttribute('aria-label'));
    add('data-testid', element.getAttribute('data-testid'));
    const role = roleOf(element);
    const text = cleanText(element.textContent);
    if (role && text) add('role-text', `${role}:${text}`);
    add('css', cssPath(element));
    return found;
  };

  const isSensitive = (element) =>
    element.type === PASSWORD || /^(current|new)-password$|one-time-code|cc-/.test(element.autocomplete || '');

  const describe = (element, kind, extra) => ({
    kind,
    selectors: selectorsFor(element),
    label: labelOf(element),
    fieldType: element.type || '',
    sensitive: isSensitive(element),
    ...extra,
  });
