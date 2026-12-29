// Shared helpers. Every string from a record, Swytchcode or an assistant goes in with textContent.
import { invoke } from "./vendor/tauri/core.js";
import { listen } from "./vendor/tauri/event.js";
import { t } from "./strings.js";
import { icon } from "./icons.js";

export const $ = (s, root = document) => root.querySelector(s);
export const $$ = (s, root = document) => [...root.querySelectorAll(s)];

// Invisible and direction-changing characters (bidi overrides and isolates, zero-width spaces,
// line separators, tag characters). An address can be written with them so that it
// reads as another one. Show them as a visible code instead. ZWJ and ZWNJ stay: Indic scripts and
// emoji need them, and they cannot reorder text.
const HIDDEN = /[\u00AD\u061C\u180E\u200B\u200E\u200F\u2028-\u202E\u2060-\u206F\uFEFF\uFFF9-\uFFFB]|\uDB40[\uDC00-\uDC7F]/g;
export const reveal = s => s.replace(HIDDEN, c => `⟨U+${c.codePointAt(0).toString(16).toUpperCase().padStart(4, "0")}⟩`);

/** el("button", {className: "primary", onclick}, "Label", child...) */
export function el(tag, props = {}, ...kids) {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    const shown = typeof v === "string" && (k === "title" || k === "textContent" || k.startsWith("aria")) ? reveal(v) : v;
    if (k.startsWith("aria") || k.startsWith("data-") || k === "role" || k === "for") n.setAttribute(k.replace(/^aria([A-Z])/, (_, c) => "aria-" + c.toLowerCase()), shown);
    else n[k] = shown;
  }
  n.append(...kids.flat().filter(k => k != null && k !== false).map(k => (typeof k === "string" ? reveal(k) : k)));
  return n;
}

export { icon } from "./icons.js";

/** Status chip: a dot plus its label, never color alone. kind: ok | bad | pending | info | quiet */
export function chip(kind, label) {
  return el("span", { className: `state ${kind}` }, el("span", { className: "dot", ariaHidden: "true" }), label);
}

export function button(label, onclick, { primary = false, dark = false, flat = false, disabled = false, ico, title } = {}) {
  return el("button", { type: "button", className: primary ? "primary" : dark ? "dark" : flat ? "flat" : "", onclick, disabled, title }, ico ? icon(ico, 16) : null, label);
}

/** The initials of a person, beside their name. The name is always there too, so this is decoration. */
export function face(name, big = false) {
  const words = String(name ?? "").replace(HIDDEN, "").split(/[\s.]+/).map(w => [...w].find(ch => /\p{L}|\p{N}/u.test(ch))).filter(Boolean);
  return el("span", { className: big ? "face big" : "face", ariaHidden: "true" }, (words.length > 1 ? words[0] + words.at(-1) : words[0] ?? "?").toUpperCase());
}

/** Run an async action with the button busy (same width, no repeat clicks). */
export async function busy(btn, fn) {
  if (btn.getAttribute("aria-busy") === "true") return;
  btn.setAttribute("aria-busy", "true");
  btn.disabled = true;
  try { return await fn(); } finally { btn.removeAttribute("aria-busy"); btn.disabled = false; }
}

let liveTimer;
/** Polite status message, held 6 s, or 12 with something to press. Nothing depends on it: critical errors also stay inline. */
export function say(text, error = false, act = null) {
  const live = $("#live");
  live.className = error ? "error" : "";
  live.replaceChildren(text, act ? button(act.label, act.run, { flat: true, ico: act.ico }) : "");
  clearTimeout(liveTimer);
  liveTimer = setTimeout(() => (live.textContent = ""), act ? 12000 : 6000);
}

export { listen };

/** Words and a file in one body: the words on the first line, then the file as it is. */
export async function packed(words, file) {
  const first = new TextEncoder().encode(`${words}\n`), data = new Uint8Array(await file.arrayBuffer()), body = new Uint8Array(first.length + data.length);
  body.set(first);
  body.set(data, first.length);
  return body;
}

// Record fixed operation names and numeric counts only. Never capture IPC data or errors.
export const activity = [];
let frame;
function record(operation, outcome) {
  activity.push([new Date().toLocaleTimeString(), operation.replaceAll("_", " "), outcome]);
  if (activity.length > 200) activity.shift();
  if (!frame && $("#activity")) frame = requestAnimationFrame(() => {
    frame = null;
    $("#activity")?.onactivity?.();
  });
}
/** Call the Rust core. Errors come back as plain text, shown with say() and rethrown. */
export async function call(cmd, args) {
  try { return await quiet(cmd, args); } catch (e) { say(String(e), true); throw e; }
}
/** Same, without the toast: for polling and checks where failure is expected. */
export async function quiet(cmd, args) {
  record(cmd, "Started");
  try {
    const result = await invoke(cmd, args);
    record(cmd, "Returned");
    return result;
  } catch (error) {
    record(cmd, "Failed");
    throw error;
  }
}

/** The head of a screen: its title, a quiet line under it, and its actions. */
export function head(title, note, ...actions) {
  return el("header", {}, el("div", { className: "head" },
    el("div", {}, el("h1", { id: "screen-title" }, title), note ? el("p", { className: "quiet" }, note) : null),
    el("div", { className: "actions" }, ...actions)));
}

/** The head of a page under another one: a way back, its own title, its own actions. */
export function subhead(parent, back, title, note, ...actions) {
  return el("header", {}, button(parent, back, { flat: true, ico: "back" }), head(title, note, ...actions).firstChild);
}

/** A place with nothing to show yet, or one that failed: what it is, why, and what to do. */
export const blank = (ico, title, text, ...actions) => el("div", { className: "start" }, icon(ico, 32), el("h2", {}, title), text ? el("p", { className: "quiet" }, text) : null, ...actions);

/** The page of one record: who, where things stand, the facts, then details, story and next step side by side. */
export function recordPage(top, { stands, facts, details, story, next }) {
  return [top, stands ? el("p", { className: "stands" }, icon(stands[0], 20), stands[1]) : "", factLine(facts),
    el("div", { className: "record" }, el("div", { className: "stack" }, ...details), el("div", { className: "stack" }, ...story), el("div", { className: "stack next" }, ...next))];
}
export const factLine = facts => el("dl", { className: "keyfacts" }, ...facts.map(([label, value, kind]) => el("div", {}, el("dt", {}, label), el("dd", { className: kind ?? "" }, value))));

/** One line of a settings or account page: what it is, its value with a quiet note, and its buttons. */
export function line(label, value, note, ...actions) {
  return el("div", { className: "line", role: "group", ariaLabel: label }, el("div", { className: "quiet" }, label),
    el("div", {}, el("div", {}, value), note ? el("small", {}, note) : null), el("div", { className: "actions" }, ...actions));
}
export const lines = (...rows) => el("div", { className: "linelist" }, ...rows);

/** An on/off switch. change(on) may throw: the switch then goes back. */
export function toggle(label, checked, change, { disabled = false } = {}) {
  const input = el("input", { type: "checkbox", role: "switch", checked, disabled, ariaLabel: label });
  input.onchange = async () => {
    input.disabled = true;
    try { await change(input.checked); } catch { input.checked = !input.checked; }
    input.disabled = disabled;
  };
  return input;
}

/** A question before a change. run() does it; its error is shown in place and nothing closes. */
export function confirm({ title, text, note, yes, no = t("page.cancel"), run, roomy = false, extra = [] }) {
  const out = el("p", { role: "status", className: "small bad" });
  const d = dialog({ title, body: [...[].concat(text).map(x => typeof x === "string" ? el("p", {}, x) : x), note ? el("p", { className: "quiet small" }, note) : null, out].filter(Boolean),
    actions: [...(no ? [button(no, () => d.close())] : []), ...extra, button(yes, ev => busy(ev.currentTarget, async () => {
      out.textContent = "";
      try { if (await run(out) !== false) d.close(); } catch (e) { out.textContent = e?.message ?? String(e); }
    }), { primary: true })] });
  if (roomy) d.classList.add("roomy");
  return d;
}

/** A saved UTC time in this computer's own time: the clock for today, the date too for older ones. */
export function when(iso) {
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return iso ?? "";
  const time = at.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  return at.toDateString() === new Date().toDateString() ? time : `${at.toLocaleDateString([], { day: "numeric", month: "short" })}, ${time}`;
}

/** Native table with header row; rows are arrays of cells (string, Node or {num: v}). */
export function table(headers, rows, caption) {
  const cell = (c, tag) => {
    if (c instanceof Node) return el(tag, {}, c);
    if (c && typeof c === "object" && "num" in c) return el(tag, { className: "num" }, String(c.num));
    if (c && typeof c === "object" && "note" in c) return el(tag, { className: "note" }, c.note ?? "");
    if (c && typeof c === "object" && "name" in c) return el(tag, { className: "name", title: c.name }, c.name);
    return el(tag, {}, c ?? "");
  };
  // A wide table scrolls sideways: keyboard users must be able to focus it to scroll (WCAG 2.1.1).
  return el("div", { className: "scroller", tabIndex: 0, role: "region", ariaLabel: caption || headers.join(", ").replaceAll("#", "") }, el("table", {},
    caption ? el("caption", { className: "sr" }, caption) : null,
    el("thead", {}, el("tr", {}, ...headers.map(h => { const th = el("th", { scope: "col" }, h.replace(/^#/, "")); if (h.startsWith("#")) th.className = "num"; return th; }))),
    el("tbody", {}, ...rows.map(r => r instanceof Node ? r : el("tr", {}, ...r.map(c => cell(c, "td")))))));
}

/** Labelled meter. value/max in the same unit; unknown max shows an indeterminate bar. */
export function meter(label, value, max, text) {
  const pct = max ? Math.min(100, (value / max) * 100) : 0;
  const bar = el("div", { className: "track", role: "progressbar", ariaLabel: label, "aria-valuemin": 0, "aria-valuemax": 100, "aria-valuetext": text });
  if (max) bar.setAttribute("aria-valuenow", Math.round(pct));
  bar.append(el("div", { className: "fill" + (max && value > max ? " over" : ""), style: `width:${pct}%` }));
  return bar;
}

/** Modal dialog. Focus starts on the first action, which must be the safe one (Cancel / Back). */
export function dialog({ title, body, actions, wide = false }) {
  const d = $("#dialog");
  d.className = wide ? "wide" : "";
  d.replaceChildren(
    el("div", { className: "dialoghead" }, el("h2", { id: "dialog-title" }, title), button(t("page.close"), () => d.close(), { flat: true, ico: "close" })),
    el("div", { className: "content" }, ...[].concat(body)),
    actions?.length ? el("div", { className: "dialogfoot" }, ...actions) : "");
  // A closed dialog is emptied, so work that watches its own part of it (a sign-in that polls) stops.
  d.onclose = () => { if (!d.open) d.replaceChildren(); };
  if (!d.open) d.showModal();
  (actions?.[0] ?? $("button", d)).focus();
  return d;
}

export const n = v => Number(v).toLocaleString("en-US");

/** A Swytchcode problem in plain words. Never echo a CLI response, a login link or OAuth state. */
export function connectionProblem(error) {
  const message = String(error).toLowerCase();
  if (message.includes("refused the saved api key")) return t("signin.keyRefused");
  if (message.includes("not signed in to swytchcode")) return t("signin.signedOut");
  if (message.includes("swytchcode can't be reached")) return t("signin.offline");
  if (message.includes("is busy")) return t("signin.busy");
  return t("signin.failed");
}

/** A form in a dialog. fields: [{ key, label, value, type, hint, options, rows, pick }]. save(values) may throw. */
export function form({ title, note, fields, yes, save, extra = [] }) {
  const inputs = {};
  const view = fields.map(f => {
    const input = f.pick ?? (f.options ? el("select", {}, ...f.options.map(([value, label]) => el("option", { value, selected: value === f.value }, label)))
      : f.rows ? el("textarea", { rows: f.rows, value: f.value ?? "" })
        : el("input", { type: f.type ?? "text", autocomplete: "off", ...(f.type === "checkbox" ? { checked: !!f.value } : { value: f.value ?? "" }), placeholder: f.placeholder ?? "" }));
    inputs[f.key] = input;
    if (f.pick) $("input", f.pick).setAttribute("aria-label", f.label);  // or the label would read out the whole list
    if (f.type === "checkbox") return el("label", { className: "row" }, input, el("span", {}, f.label));
    return el("label", { className: "field" }, el("span", {}, f.label), input, f.hint ? el("small", {}, f.hint) : null);
  });
  const values = () => Object.fromEntries(Object.entries(inputs).map(([k, i]) => [k, i.type === "checkbox" ? i.checked : i.value]));
  const d = confirm({ title, text: view, note, yes, extra, run: () => save(values()) });
  for (const i of Object.values(inputs)) if (i.tagName === "INPUT") i.onkeydown = ev => { if (ev.key === "Enter") { ev.preventDefault(); $("button.primary", d).click(); } };
  const first = Object.values(inputs)[0];
  (first?.matches("div") ? $("input", first) : first)?.focus();
  return d;
}

/** A value that can be changed right where it stands. edit: { value, type, options, bad, save(value) }. */
export function inplace(label, value, edit) {
  const box = el("div", { className: value ? "" : "quiet" });
  const show = () => box.replaceChildren(el("button", { type: "button", className: edit.bad ? "inplace bad" : "inplace", ariaLabel: `${t("contact.edit")} ${label}`, title: t("contact.edit"), onclick: change }, el("span", {}, value || t("contact.missing")), icon("edit", 14)));
  const change = () => {
    const input = edit.options ? el("select", { ariaLabel: label }, ...edit.options.map(([v, l]) => el("option", { value: v, selected: v === (edit.value ?? "") }, l))) : el("input", { type: edit.type ?? "text", ariaLabel: label, value: edit.value ?? "" });
    const back = () => { show(); $("button", box).focus(); };
    const save = button(t("page.save"), () => busy(save, async () => { if (input.value === (edit.value ?? "")) return back(); try { await edit.save(input.value); } catch (e) { say(String(e?.message ?? e), true); input.focus(); } }));
    input.onkeydown = ev => { ev.stopPropagation(); if (ev.key === "Enter") { ev.preventDefault(); save.click(); } else if (ev.key === "Escape") back(); };
    box.replaceChildren(el("div", { className: "changing" }, input, save, button(t("page.cancel"), back, { flat: true })));
    input.focus();
  };
  show();
  return box;
}

/** One detail of a record, with `edit` as above when it can be changed. */
export const fact = (name, label, value, edit) => el("div", {}, el("dt", {}, icon(name, 18), label), el("dd", { className: value ? "" : "quiet" }, edit ? inplace(label, value, edit) : value || t("contact.missing")));

let pickers = 0;
/** A box that finds one record by typing. Its .value is the record's id, or "" when none is chosen. */
export function picker({ command, value = null, name = r => r.name, note = () => "" }) {
  const id = `picks-${++pickers}`, input = el("input", { type: "search", autocomplete: "off", value: value ? name(value) : "", placeholder: t("pick.hint"), role: "combobox", "aria-expanded": "false", "aria-controls": id });
  const hits = el("div", { id, role: "listbox", ariaLabel: t("pick.found") }), box = el("div", { className: "picker" }, input, hits);
  let at = 0, asked = 0, wait, found = [];
  box.value = value?.id ?? "";
  const close = () => { found = []; hits.replaceChildren(); input.setAttribute("aria-expanded", "false"); input.removeAttribute("aria-activedescendant"); };
  const mark = to => { at = (to + found.length) % found.length; [...hits.children].forEach((o, i) => o.setAttribute("aria-selected", String(i === at))); input.setAttribute("aria-activedescendant", `${id}-${at}`); };
  const take = r => { box.value = r.id; input.value = name(r); close(); };
  const look = async () => {
    const mine = ++asked, { rows } = await quiet(command, { query: { search: input.value, limit: 6 } });
    if (mine !== asked || !input.isConnected) return;
    found = rows;
    hits.replaceChildren(...rows.map((r, i) => el("div", { role: "option", id: `${id}-${i}`, onclick: ev => { ev.preventDefault(); take(r); } }, el("span", { className: "grow" }, name(r)), el("small", {}, note(r)))));
    input.setAttribute("aria-expanded", String(rows.length > 0));
    if (rows.length) mark(0);
  };
  input.oninput = () => { box.value = ""; asked++; close(); clearTimeout(wait); wait = setTimeout(look, 120); };
  input.onblur = () => setTimeout(close, 150);  // after a click on one of them
  input.onkeydown = ev => {
    if (!found.length) { if (ev.key === "ArrowDown") { ev.preventDefault(); look(); } return; }
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp") { ev.preventDefault(); mark(at + (ev.key === "ArrowDown" ? 1 : -1)); }
    else if (ev.key === "Enter") { ev.preventDefault(); take(found[at]); }
    else if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); close(); }
  };
  return box;
}

/** Money is kept in the smallest unit (paise, cents, pence). */
export function money(minor, currency) {
  if (minor == null) return "";
  return new Intl.NumberFormat(currency === "INR" ? "en-IN" : currency === "GBP" ? "en-GB" : "en-US", { style: "currency", currency, minimumFractionDigits: minor % 100 ? 2 : 0 }).format(minor / 100);
}
/** A map of currency to amount, as one line. Currencies are never added together. */
export const moneys = map => Object.entries(map ?? {}).map(([c, v]) => money(v, c)).join(" + ");

export const two = v => String(v).padStart(2, "0");
/** A day on this computer, as YYYY-MM-DD. */
export const isoDay = d => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
export const today = () => isoDay(new Date());
/** Counted from noon, which exists on every day, also when the clocks change. */
export const addDays = (iso, n) => { const d = new Date(`${iso}T12:00`); d.setDate(d.getDate() + n); return isoDay(d); };
/** The time a person typed, with the offset this computer has on that day. */
export function withOffset(local) {
  const min = -new Date(local).getTimezoneOffset(), part = v => two(Math.trunc(v));
  return `${local.slice(0, 16)}:00${min < 0 ? "-" : "+"}${part(Math.abs(min) / 60)}:${part(Math.abs(min) % 60)}`;
}
export const dayName = iso => iso ? new Date(`${iso}T00:00`).toLocaleDateString([], { day: "numeric", month: "short", year: "numeric" }) : "";
