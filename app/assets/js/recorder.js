  const STORAGE_KEY = '__agentic_recording';
  const MAX_EVENTS = 200;
  const SECRET = '<rahasia>';
  const TYPE_DEBOUNCE_MS = 400;

  let active = false;
  let session = { url: '', events: [] };
  let typeTimer = null;
  let pendingType = null;

  const persist = () => {
    try {
      sessionStorage.setItem(STORAGE_KEY, JSON.stringify({ active, session }));
    } catch (error) {
      return;
    }
  };

  const restore = () => {
    try {
      const saved = JSON.parse(sessionStorage.getItem(STORAGE_KEY) || 'null');
      if (!saved || !saved.active) return;
      active = true;
      session = saved.session;
    } catch (error) {
      active = false;
    }
  };

  const push = (event) => {
    if (!active || session.events.length >= MAX_EVENTS) return;
    session.events.push({ ...event, url: location.href });
    persist();
  };

  const flushType = () => {
    clearTimeout(typeTimer);
    if (!pendingType) return;
    const element = pendingType;
    pendingType = null;
    const value = isSensitive(element) ? SECRET : element.value;
    push(describe(element, 'type', { value }));
  };

  const clickable = (target) =>
    target.closest('a, button, input[type=submit], input[type=button], [role=button], [role=link], [onclick]') || target;

  const onClick = (event) => {
    if (!(event.target instanceof Element)) return;
    const element = clickable(event.target);
    if (element.matches('input:not([type=submit]):not([type=button]), textarea, select, label')) return;
    flushType();
    push(describe(element, 'click', { value: '' }));
  };

  const onInput = (event) => {
    const element = event.target;
    if (!(element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement)) return;
    if (element.type === 'file' || element.type === 'checkbox' || element.type === 'radio') return;
    if (pendingType && pendingType !== element) flushType();
    pendingType = element;
    clearTimeout(typeTimer);
    typeTimer = setTimeout(flushType, TYPE_DEBOUNCE_MS);
  };

  const onChange = (event) => {
    const element = event.target;
    if (element instanceof HTMLSelectElement) {
      flushType();
      const option = element.selectedOptions[0];
      push(describe(element, 'select', { value: option ? cleanText(option.textContent) : element.value }));
    }
    if (element instanceof HTMLInputElement && element.type === 'file') {
      flushType();
      const names = Array.from(element.files || []).map((file) => file.name).join(', ');
      push(describe(element, 'upload', { value: names }));
    }
    if (element instanceof HTMLInputElement && (element.type === 'checkbox' || element.type === 'radio')) {
      flushType();
      push(describe(element, 'click', { value: element.checked ? 'checked' : 'unchecked' }));
    }
  };

  const onNavigate = () => {
    flushType();
    push({ kind: 'navigate', selectors: [], label: document.title, value: location.href });
  };

  const attach = () => {
    document.addEventListener('click', onClick, true);
    document.addEventListener('input', onInput, true);
    document.addEventListener('change', onChange, true);
    window.addEventListener('popstate', onNavigate);
    window.addEventListener('hashchange', onNavigate);
    window.addEventListener('beforeunload', flushType);
  };

  const detach = () => {
    document.removeEventListener('click', onClick, true);
    document.removeEventListener('input', onInput, true);
    document.removeEventListener('change', onChange, true);
    window.removeEventListener('popstate', onNavigate);
    window.removeEventListener('hashchange', onNavigate);
    window.removeEventListener('beforeunload', flushType);
  };

  const start = () => {
    session = { url: location.href, events: [] };
    active = true;
    persist();
    return true;
  };

  const stop = () => {
    flushType();
    active = false;
    const result = JSON.stringify(session);
    try {
      sessionStorage.removeItem(STORAGE_KEY);
    } catch (error) {
      session = { url: '', events: [] };
    }
    return result;
  };

  const drain = () => {
    flushType();
    const result = JSON.stringify(session);
    session = { url: location.href, events: [] };
    persist();
    return result;
  };

  const resume = () => {
    if (!active) start();
    return true;
  };

  const status = () => ({ active, events: session.events.length });

  restore();
  attach();
  window.__agenticRecorder = { start, stop, drain, resume, status, detach };
