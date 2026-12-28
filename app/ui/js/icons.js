// SwytchFlow's own icons. 24 grid, one round line, and one solid part in each: the same idea as the
// logo, where the solid side of the switch is the side you control. They stand for a kind of thing
// (mail, a payment, a file), never for another company: a connected app is named in words.
const box = (x, y, w, h, r) => `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1-${r} ${r}h-${w - 2 * r}a${r} ${r} 0 0 1-${r}-${r}v-${h - 2 * r}a${r} ${r} 0 0 1 ${r}-${r}z`;
const dot = (x, y, r) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0-${2 * r} 0z`;
const BUBBLE = "M6 4h12a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3h-6l-5 4v-4H6a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3z";
const PAGE = "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z";

// name: [line, solid]
export const ICONS = {
  // Places
  today: [`${box(4, 5, 16, 15, 3)}M8 3v4M16 3v4`, box(7.5, 11, 5, 5, 1.2)],
  contacts: ["M3 20c0-3.4 2.6-5.6 6-5.6s6 2.2 6 5.6M15.6 4.7a3.6 3.6 0 0 1 0 6.6M17.6 14.7c2.1.7 3.4 2.6 3.4 5.3", dot(9, 8, 3.6)],
  deals: [box(3.5, 4, 4.6, 16, 1.6) + box(15.9, 4, 4.6, 12, 1.6), box(9.2, 3.2, 5.6, 9.6, 2)],
  approvals: [box(2, 6, 20, 12, 6), dot(16, 12, 3.3)],
  assistant: [BUBBLE, box(7, 8.5, 7.5, 4, 2)],
  apps: [box(3.5, 3.5, 7, 7, 2) + box(3.5, 13.5, 7, 7, 2) + box(13.5, 13.5, 7, 7, 2), dot(17, 7, 4)],
  settings: [`M3 8h8.5M18.5 8H21M3 16h2.5M12.5 16H21${dot(9, 16, 3)}`, dot(15, 8, 3.8)],
  // Actions
  add: ["M12 5v14M5 12h14"],
  check: ["M4.5 12.5l5 5L20 6.5"],
  close: ["M6 6l12 12M18 6L6 18"],
  right: ["M9.5 5.5L16 12l-6.5 6.5"],
  down: ["M5.5 9.5L12 16l6.5-6.5"],
  back: ["M14.5 5.5L8 12l6.5 6.5"],
  search: [`${dot(10.5, 10.5, 6.5)}M15.5 15.5L21 21`],
  undo: ["M8 5L4 9l4 4M4 9h10.5a5 5 0 0 1 0 10H9"],
  edit: ["M4 20l1-4.5L16 4.5l3.5 3.5L8.5 19z", "M16 3.6L20.4 8l-2.6 2.6-4.4-4.4z"],
  remove: ["M5 7h14M9.5 7V4h5v3M7 7l1 13h8l1-13"],
  send: ["M21 3.5L3.5 10.5l7 3 3 7z", "M21 3.5L10.5 13.5l3 7z"],
  // Kinds of work
  email: [box(3, 5, 18, 14, 2.5), "M4 5.4h16L12 12.6z"],
  meeting: [`${box(4, 5, 16, 15, 3)}M8 3v3M16 3v3M12 12.5v2.7l2 1.3`, "M4 9.6V8a3 3 0 0 1 3-3h10a3 3 0 0 1 3 3v1.6z"],
  task: ["M20 11.5V17a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3h7.5M8.5 11.5l3.2 3.2L20.5 6"],
  note: [`${PAGE}M8.5 13h7M8.5 16.5h4`, "M13.4 2.6L19.4 8.6h-6z"],
  company: ["M4 20.5h16M6 20.5V5a1.5 1.5 0 0 1 1.5-1.5h9A1.5 1.5 0 0 1 18 5v15.5M9.5 8h1M13.5 8h1M9.5 12h1M13.5 12h1", box(10, 15.5, 4, 5, .8)],
  person: ["M4.5 20.5c0-3.8 3.2-6.2 7.5-6.2s7.5 2.4 7.5 6.2", dot(12, 8, 4)],
  clock: [`${dot(12, 12, 8.5)}M12 7.5V12l3 2`],
  // Kinds of apps
  team: ["M9 15.5H6.5L3 18.5V7a3 3 0 0 1 3-3h7a3 3 0 0 1 3 3", "M12 9h6.5A2.5 2.5 0 0 1 21 11.5V21l-3.2-2.8H12a2.5 2.5 0 0 1-2.5-2.5v-4.2A2.5 2.5 0 0 1 12 9z"],
  chat: ["M12 4c5 0 9 3.2 9 7.4s-4 7.4-9 7.4c-1 0-2-.1-2.9-.4L4.5 20.500l1-3.700C3.9 15.4 3 13.5 3 11.4 3 7.2 7 4 12 4z", box(8, 9.6, 8, 3.6, 1.8)],
  phone: [`${box(6.5, 2.5, 11, 19, 2.5)}M11 18.500h2`, box(9, 6, 6, 4, 1.4)],
  card: [box(3, 5.5, 18, 13, 2.5) + "M6.5 15h3", "M3 8.500h18v3.200H3z"],
  rupee: [`${dot(12, 12, 9)}M8.5 7.500h7M8.5 10.500h7M8.5 13.300h2.300c4.4 0 4.4-5.8 0-5.800M8.5 13.300l5 4`],
  folder: ["M3 9h18v8.500a2.5 2.5 0 0 1-2.5 2.500h-13A2.5 2.5 0 0 1 3 17.500z", "M3 9V6.500A2.5 2.5 0 0 1 5.5 4h4L12 6.500h6.500A2.5 2.5 0 0 1 21 9z"],
  sheet: [`${box(3.5, 4, 17, 16, 2.5)}M3.5 14.500h17M9.5 9.500V20`, "M3.5 9.500v-3A2.5 2.5 0 0 1 6 4h12a2.5 2.5 0 0 1 2.5 2.500v3z"],
  page: [`${PAGE}M8.5 16.500h7`, box(8, 10.3, 8, 3.4, 1.4)],
  parcel: ["M4 8v8.500l8 4.5 8-4.500V8M12 12.500V21", "M12 3l8.5 4.700L12 12.5 3.5 7.700z"],
  video: [box(2.5, 6, 13, 12, 2.5), "M17 10.800l4.5-3v8.400l-4.5-3z"],
  lead: ["M3 20.500c0-3.5 2.8-5.8 6.5-5.800s6.5 2.3 6.5 5.800M18.5 6v6M15.5 9h6", dot(9.5, 8, 3.8)],
  // The engine and this computer
  engine: [`${dot(5.5, 12, 3)}M8.5 12h5.5`, dot(17.5, 12, 4)],
  lock: ["M8 11V8a4 4 0 0 1 8 0v3", box(4.5, 10.5, 15, 10.5, 2.5)],
  computer: [`${box(3, 4, 18, 12, 2.5)}M12 16v3`, box(7.5, 18.3, 9, 2.7, 1.3)],
  alert: [`${dot(12, 12, 9)}M12 7.500v5.5`, dot(12, 16.3, 1.2)],
};

const NS = "http://www.w3.org/2000/svg";
const node = (tag, a) => { const e = document.createElementNS(NS, tag); for (const [k, v] of Object.entries(a)) e.setAttribute(k, v); return e; };
/** Decoration beside words, so a screen reader skips it. */
export function icon(name, size = 18) {
  const [line, solid] = ICONS[name];
  const s = node("svg", { width: size, height: size, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-width": size < 18 ? 2 : 1.75, "stroke-linecap": "round", "stroke-linejoin": "round", "aria-hidden": "true" });
  s.append(node("path", { d: line }));
  if (solid) s.append(node("path", { d: solid, fill: "currentColor", stroke: "none", class: "solid" }));
  return s;
}
