const SVG_OPEN = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">';

const CHAT_ICONS = {
  avatar: '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="12" fill="var(--acc)"/><path d="M12 5.8l1.5 3.9 3.9 1.5-3.9 1.5-1.5 3.9-1.5-3.9-3.9-1.5 3.9-1.5z" fill="#fff"/></svg>',
  copy: SVG_OPEN + '<rect x="9" y="9" width="11" height="11" rx="2.5"/><path d="M5 15V6.5A2.5 2.5 0 0 1 7.5 4H15"/></svg>',
  check: SVG_OPEN + '<path d="m5 12.5 4.5 4.5L19 7.5"/></svg>',
  cross: SVG_OPEN + '<path d="M6 6l12 12M18 6 6 18"/></svg>',
  warn: SVG_OPEN + '<path d="M12 4 3 19.5h18z"/><path d="M12 10v4.5M12 17.2h.01"/></svg>',
  chevron: SVG_OPEN + '<path d="m6 9 6 6 6-6"/></svg>',
  link: SVG_OPEN + '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/></svg>',
  dot: SVG_OPEN + '<circle cx="12" cy="12" r="3.5" fill="currentColor"/></svg>',
  circle: SVG_OPEN + '<circle cx="12" cy="12" r="7"/></svg>',
  spinner: '<span class="spinner" aria-hidden="true"></span>'
};
