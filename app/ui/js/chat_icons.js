const SVG_OPEN = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">';

const CHAT_ICONS = {
  copy: SVG_OPEN + '<rect x="9" y="9" width="11" height="11" rx="2.5"/><path d="M5 15V6.5A2.5 2.5 0 0 1 7.5 4H15"/></svg>',
  check: SVG_OPEN + '<path d="m5 12.5 4.5 4.5L19 7.5"/></svg>',
  cross: SVG_OPEN + '<path d="M6 6l12 12M18 6 6 18"/></svg>',
  warn: SVG_OPEN + '<path d="M12 4 3 19.5h18z"/><path d="M12 10v4.5M12 17.2h.01"/></svg>',
  chevron: SVG_OPEN + '<path d="m6 9 6 6 6-6"/></svg>',
  link: SVG_OPEN + '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/></svg>',
  dot: SVG_OPEN + '<circle cx="12" cy="12" r="3.5" fill="currentColor"/></svg>',
  circle: SVG_OPEN + '<circle cx="12" cy="12" r="7"/></svg>',
  globe: SVG_OPEN + '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>',
  search: SVG_OPEN + '<circle cx="11" cy="11" r="7"/><path d="m20 20-4-4"/></svg>',
  sparkle: SVG_OPEN + '<path d="M12 3.5 13.8 9l5.7 1.8-5.7 1.9L12 18.5l-1.8-5.8L4.5 10.8 10.2 9z"/></svg>',
  pencil: SVG_OPEN + '<path d="M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16z"/><path d="m13.5 6.5 4 4"/></svg>',
  terminal: SVG_OPEN + '<rect x="3" y="4.5" width="18" height="15" rx="2.5"/><path d="m7 10 3 2.5L7 15M12.5 15H17"/></svg>',
  plug: SVG_OPEN + '<path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4"/></svg>',
  note: SVG_OPEN + '<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5M9 13h6M9 17h4"/></svg>',
  pointer: SVG_OPEN + '<path d="m5 4 14 6.5-6 1.9-2 6.1z"/></svg>',
  spinner: '<span class="spinner" aria-hidden="true"></span>'
};

const STEP_KIND_ICONS = {
  browser: CHAT_ICONS.globe,
  search: CHAT_ICONS.search,
  think: CHAT_ICONS.sparkle,
  edit: CHAT_ICONS.pencil,
  term: CHAT_ICONS.terminal,
  plug: CHAT_ICONS.plug,
  note: CHAT_ICONS.note,
  click: CHAT_ICONS.pointer,
  ok: CHAT_ICONS.check,
  err: CHAT_ICONS.cross,
  warn: CHAT_ICONS.warn
};
