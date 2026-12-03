// One icon family: 20px grid, 1.5 stroke, round caps. Vellum's set, plus ScreenCut's editor tools
// drawn on the same grid.
const s = (d: string) =>
  `<svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;

export const icons = {
  // from Vellum
  keyboard: s(`<rect x="2.75" y="5.25" width="14.5" height="9.5" rx="1.75"/><path d="M5.75 8.25h.01M8.75 8.25h.01M11.75 8.25h.01M14.25 8.25h.01M5.75 11.75h8.5"/>`),
  gear: s(`<circle cx="10" cy="10" r="2.4"/><path d="M10 2.75v1.6M10 15.65v1.6M17.25 10h-1.6M4.35 10h-1.6M15.1 4.9l-1.15 1.15M6.05 13.95 4.9 15.1M15.1 15.1l-1.15-1.15M6.05 6.05 4.9 4.9"/>`),
  copy: s(`<rect x="7" y="7" width="9.25" height="9.25" rx="1.75"/><path d="M13 7V5.5a1.75 1.75 0 0 0-1.75-1.75H5.5A1.75 1.75 0 0 0 3.75 5.5v5.75A1.75 1.75 0 0 0 5.5 13H7"/>`),
  trash: s(`<path d="M4 6h12M8.25 6V4.5h3.5V6M5.5 6l.75 10h7.5l.75-10"/>`),
  check: s(`<path d="m4.5 10.5 3.5 3.5 7.5-8"/>`),
  x: s(`<path d="m5.5 5.5 9 9M14.5 5.5l-9 9"/>`),
  plus: s(`<path d="M10 4.5v11M4.5 10h11"/>`),
  minus: s(`<path d="M4.5 10h11"/>`),
  insert: s(`<path d="M10 3.5v9M6.5 9 10 12.5 13.5 9"/><path d="M4 16.25h12"/>`),
  external: s(`<path d="M11 4h5v5M16 4l-7 7"/><path d="M14 11.5v3.25c0 .7-.55 1.25-1.25 1.25h-7.5C4.55 16 4 15.45 4 14.75v-7.5C4 6.55 4.55 6 5.25 6H8.5"/>`),
  alert: s(`<path d="M10 3.25 17 15.5H3Z"/><path d="M10 8.25v3.25M10 13.6h.01"/>`),
  info: s(`<circle cx="10" cy="10" r="6.75"/><path d="M10 9v4.25M10 6.6h.01"/>`),
  window: s(`<rect x="3" y="4" width="14" height="12" rx="2"/><path d="M3 7.5h14M5.75 5.75h.01M8 5.75h.01"/>`),
  folder: s(`<path d="M3.25 6.25c0-.97.78-1.75 1.75-1.75h3l1.75 1.75H15c.97 0 1.75.78 1.75 1.75v6.5c0 .97-.78 1.75-1.75 1.75H5c-.97 0-1.75-.78-1.75-1.75Z"/>`),
  // ScreenCut tools
  select: s(`<path d="M5.25 3.75 15 9.1l-4.3 1.15-2.2 4.15Z"/>`),
  arrow: s(`<path d="M4.75 15.25 15 5"/><path d="M8.75 4.75H15.25v6.5"/>`),
  line: s(`<path d="M4.75 15.25 15.25 4.75"/>`),
  rect: s(`<rect x="3.75" y="5" width="12.5" height="10" rx="1.5"/>`),
  ellipse: s(`<ellipse cx="10" cy="10" rx="6.5" ry="5.25"/>`),
  text: s(`<path d="M5 5.25h10M10 5.25v10M7.75 15.25h4.5"/>`),
  step: s(`<circle cx="10" cy="10" r="6.75"/><path d="M8.6 8.1 10.4 6.9v6.6"/>`),
  highlight: s(`<path d="M6.5 12.75 12.6 4.6l2.8 2.1-6.1 8.15H6.5Z"/><path d="M4 16.5h12"/>`),
  pen: s(`<path d="M3.75 14.25c2.25-.75 3-5.75 5.75-5.75 2.5 0 1.5 4.5 3.75 4.5 1.5 0 2.25-1.75 3-3.25"/>`),
  redact: s(`<rect x="3.75" y="3.75" width="5" height="5" rx=".75"/><rect x="11.25" y="11.25" width="5" height="5" rx=".75"/><path d="M11.25 3.75h5v5M3.75 11.25v5h5" opacity=".45"/>`),
  crop: s(`<path d="M6 3v11h11"/><path d="M3 6h11v11"/>`),
  undo: s(`<path d="M7.25 5 4 8.25l3.25 3.25"/><path d="M4.25 8.25h7.25a4 4 0 0 1 0 8H9"/>`),
  redo: s(`<path d="M12.75 5 16 8.25l-3.25 3.25"/><path d="M15.75 8.25H8.5a4 4 0 0 0 0 8H11"/>`),
  fill: s(`<rect x="4" y="5.5" width="12" height="9" rx="1.5" fill="currentColor" fill-opacity=".35"/>`),
  reset: s(`<path d="M4 10a6 6 0 1 0 1.75-4.25"/><path d="M4 3.5v3.25h3.25"/>`),
  fit: s(`<path d="M3.75 7.5V3.75H7.5M12.5 3.75h3.75V7.5M16.25 12.5v3.75H12.5M7.5 16.25H3.75V12.5"/>`),
  edit: s(`<path d="M12.6 4.4a1.9 1.9 0 0 1 2.7 2.7L7.6 14.8l-3.35.95.95-3.35Z"/><path d="m11.25 5.75 2.95 2.95"/>`),
  capture: s(`<path d="M6 3.5H4.75c-.7 0-1.25.55-1.25 1.25V6M14 3.5h1.25c.7 0 1.25.55 1.25 1.25V6M16.5 14v1.25c0 .7-.55 1.25-1.25 1.25H14M6 16.5H4.75c-.7 0-1.25-.55-1.25-1.25V14"/><rect x="7" y="7" width="6" height="6" rx="1"/>`),
  // The premium set, on the same grid
  search: s(`<circle cx="8.75" cy="8.75" r="5"/><path d="m12.5 12.5 3.75 3.75"/>`),
  chevron: s(`<path d="M7.5 4.5 13 10l-5.5 5.5"/>`),
  play: s(`<path d="M6.75 4.75v10.5L15.25 10Z" fill="currentColor"/>`),
  record: s(`<rect x="2.75" y="5.25" width="10.5" height="9.5" rx="1.75"/><path d="m13.25 8.75 4-2.25v7l-4-2.25"/>`),
  timer: s(`<circle cx="10" cy="11" r="6"/><path d="M10 8v3l2 1.5M8 2.75h4"/>`),
  history: s(`<path d="M3.75 10a6.25 6.25 0 1 0 1.9-4.5"/><path d="M3.5 3.5v2.75h2.75"/><path d="M10 6.75V10l2.25 1.5"/>`),
  pin: s(`<path d="M7.25 3.5h5.5M8.5 3.5v4.75L6 11.25h8l-2.5-3V3.5"/><path d="M10 11.25v5.25"/>`),
  screen: s(`<rect x="2.75" y="3.75" width="14.5" height="9.5" rx="1.75"/><path d="M7.5 16.25h5M10 13.25v3"/>`),
  image: s(`<rect x="3" y="4" width="14" height="12" rx="2"/><circle cx="7.5" cy="8" r="1.25"/><path d="m3.5 14 4-4 3 3 2-2 4 4"/>`),
  colour: s(`<path d="M13.6 3.4a1.9 1.9 0 0 1 2.7 2.7l-1.8 1.8-2.7-2.7Z"/><path d="m10.6 6.4 3 3"/><path d="M12.1 7.9 5.5 14.5l-.75 2.25 2.25-.75 6.6-6.6"/>`),
  spotlight: s(`<path fill="currentColor" fill-opacity=".32" stroke="none" fill-rule="evenodd" d="M2.75 3.75h14.5v12.5H2.75Zm4 3.5v5.5h6.5v-5.5Z"/><rect x="6.75" y="7.25" width="6.5" height="5.5" rx=".75"/>`),
  background: s(`<rect x="2.75" y="2.75" width="14.5" height="14.5" rx="3" fill="currentColor" fill-opacity=".16"/><rect x="5.75" y="6.25" width="8.5" height="7.5" rx="1"/>`),
  scan: s(`<path d="M3.5 6.5v-2a1 1 0 0 1 1-1h2M13.5 3.5h2a1 1 0 0 1 1 1v2M16.5 13.5v2a1 1 0 0 1-1 1h-2M6.5 16.5h-2a1 1 0 0 1-1-1v-2"/><path d="M7 7.25h6M10 7.25v5.5"/>`),
  shield: s(`<path d="M10 2.75 15.75 5v4.5c0 3.5-2.5 6.25-5.75 7.75C6.75 15.75 4.25 13 4.25 9.5V5Z"/><path d="M7.5 9.75h5"/>`),
  more: s(`<path d="M5 10h.01M10 10h.01M15 10h.01" stroke-width="2.25"/>`),
  min: `<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5h10" stroke="currentColor" stroke-width="1"/></svg>`,
  max: `<svg viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="0.5" width="9" height="9" rx="1" fill="none" stroke="currentColor" stroke-width="1"/></svg>`,
  close: `<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0 0l10 10M10 0 0 10" stroke="currentColor" stroke-width="1"/></svg>`,
};

export type IconName = keyof typeof icons;
