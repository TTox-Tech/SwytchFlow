// The frame around every page: the menu, the top bar, the one search, and the panel on the right.
import { $, $$, el, icon, button, dialog, dayName, isoDay, quiet, when } from "./ui.js";
import { S, keep, kept, dealWord } from "./state.js";
import { go, place, showShortcuts } from "./app.js";
import { addContact } from "./screens/contacts.js";
import { companyForm } from "./screens/companies.js";
import { editDeal } from "./screens/deals.js";
import { chatBusy, mountChat, newChat, leaveFocus } from "./screens/assistant.js";
import { putOff, taskEdit } from "./tasks.js";
import { t } from "./strings.js";

// The menu, in groups. Alt and a number opens a place by its order here.
const GROUPS = [["", ["today", "calendar", "approvals"]], ["customers", ["contacts", "companies", "deals"]], ["smart", ["assistant", "apps"]], ["", ["settings"]]];
export const PLACES = GROUPS.flatMap(g => g[1]);

const bare = (ico, label, onclick) => el("button", { type: "button", className: "flat bare", ariaLabel: label, title: label, onclick }, icon(ico, 20));
const count = name => name === "approvals" ? el("span", { className: "count", title: t("nav.waiting") }) : null;

/** A short list of things to do, under the button that opens it. */
export function menu(opener, items) {
  const box = el("div", { className: "menu", popover: "auto" }, ...items.map(([ico, label, run]) => button(label, () => { box.hidePopover(); run(); }, { flat: true, ico })));
  box.addEventListener("toggle", ev => { if (ev.newState === "closed") box.remove(); });
  box.onkeydown = ev => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[ev.key], all = $$("button", box);
    if (step) { ev.preventDefault(); all.at((all.indexOf(document.activeElement) + step) % all.length).focus(); }
  };
  document.body.append(box);
  box.showPopover();
  const at = opener.getBoundingClientRect();
  box.style.top = `${at.bottom + 6}px`;
  box.style.left = `${Math.max(8, Math.min(at.left, innerWidth - box.offsetWidth - 8))}px`;
  $("button", box).focus();
  return box;
}
const adding = () => [["lead", t("contact.add"), addContact], ["companies", t("company.add"), () => companyForm(null)], ["deals", t("deal.addOne", { deal: dealWord() }), () => editDeal(null)], ["task", t("task.new"), () => taskEdit(null)], ["upload", t("import.title"), () => go("import")]];

/** How a found record looks, and what opens it. */
const HIT = {
  contact: h => ["person", h.title, h.detail, () => go("contacts", { id: h.id })],
  company: h => ["companies", h.title, h.detail || t("contact.company"), () => go("companies", { id: h.id })],
  deal: h => ["deals", h.title, h.detail, () => go("deals", { id: h.id })],
  task: h => ["task", h.title, h.detail ? dayName(h.detail) : t("time.task"), () => h.contact_id ? go("contacts", { id: h.contact_id }) : go("today")],
};

/** One box that finds a page, something to do, or any record. */
export function find() {
  const input = el("input", { type: "search", placeholder: t("find.hint"), ariaLabel: t("find.title"), autocomplete: "off", spellcheck: false, role: "combobox", "aria-expanded": "true", "aria-controls": "hits" });
  const hits = el("div", { id: "hits", role: "listbox", ariaLabel: t("find.title") });
  const fixed = [...PLACES.map(p => [p, t(`nav.${p}`), t("find.page"), () => go(p)]), ...adding().map(a => [a[0], a[1], t("find.do"), a[2]]), ["keyboard", t("shortcuts.title"), t("find.do"), showShortcuts]];
  let at = 0, asked = 0, wait, d;
  const mark = to => {
    const all = $$("[role=option]", hits);
    at = all.length ? (to + all.length) % all.length : 0;
    all.forEach((o, i) => o.setAttribute("aria-selected", String(i === at)));
    all[at]?.scrollIntoView({ block: "nearest" });
    if (all[at]) input.setAttribute("aria-activedescendant", all[at].id); else input.removeAttribute("aria-activedescendant");
  };
  const paint = rows => {
    hits.replaceChildren(...rows.map(([ico, name, note, run], i) => el("div", { role: "option", id: `hit-${i}`, onclick: () => { d.close(); run(); } }, icon(ico, 20), el("span", { className: "grow" }, name), el("small", {}, note))),
      rows.length ? "" : el("div", { role: "option", "aria-disabled": "true", className: "quiet" }, t("find.none")));
    mark(0);
  };
  const look = async () => {
    const mine = ++asked, words = input.value.trim(), low = words.toLowerCase();
    const near = fixed.filter(f => f[1].toLowerCase().includes(low));
    if (!words) return paint(near);
    const found = await quiet("crm_search", { words });
    if (mine !== asked || !input.isConnected) return;
    paint([...near, ...found.map(h => HIT[h.kind](h))]);
  };
  input.oninput = () => { clearTimeout(wait); wait = setTimeout(look, 120); };
  input.onkeydown = ev => {
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp") { ev.preventDefault(); mark(at + (ev.key === "ArrowDown" ? 1 : -1)); }
    else if (ev.key === "Enter") { ev.preventDefault(); $$("[role=option]", hits)[at]?.click(); }
  };
  d = dialog({ title: t("find.title"), body: [input, hits] });
  d.classList.add("finder");
  look();
  input.focus();
}

// The panel on the right: the assistant, or a quick look at one record. The page beside it always
// keeps room to work. On a narrow window the panel covers the page instead.
const USUAL = 370, LEAST = 300, MOST = 900, PAGE = 560;
let open = null;  // "assistant", "look" or nothing
const most = () => Math.max(LEAST, Math.min(MOST, innerWidth - PAGE));
const width = to => {
  const w = Math.round(Math.max(LEAST, Math.min(to, most()))), g = $("#dock .grip");
  $("#app").style.setProperty("--dw", `${w}px`);
  g?.setAttribute("aria-valuenow", w);
  g?.setAttribute("aria-valuemax", most());
  return w;
};
const saved = () => Number(kept("dock")) || USUAL;
addEventListener("resize", () => width(saved()));

function grip() {
  const g = el("div", { className: "grip", role: "separator", tabIndex: 0, ariaLabel: t("dock.width"), title: t("dock.drag"), "aria-orientation": "vertical", "aria-valuemin": LEAST });
  const set = to => keep("dock", String(width(to)));
  g.onpointerdown = ev => {
    ev.preventDefault();
    g.setPointerCapture(ev.pointerId);
    const from = ev.clientX, was = $("#dock").offsetWidth;
    g.onpointermove = m => set(was + from - m.clientX);
    g.onpointerup = g.onpointercancel = () => { g.onpointermove = null; };
  };
  g.ondblclick = () => set(USUAL);
  g.onkeydown = ev => {
    if (ev.key !== "ArrowLeft" && ev.key !== "ArrowRight") return;
    ev.preventDefault();
    set(Math.min(saved(), most()) + (ev.key === "ArrowLeft" ? 24 : -24));
  };
  return g;
}

function show(kind, ico, title, actions, ...body) {
  open = kind;
  const dock = $("#dock");
  dock.hidden = false;
  dock.setAttribute("aria-label", title);
  dock.replaceChildren(grip(), el("header", {}, icon(ico, 22), el("h2", { className: "grow" }, title), ...actions, bare("close", t("dock.close"), close)), ...body);
  $("#app").classList.add("docked");
  $("#ask").setAttribute("aria-pressed", String(kind === "assistant"));
  $("#bell").setAttribute("aria-pressed", String(kind === "notices"));
  width(saved());
}
export function close() {
  leaveFocus();
  open = null;
  $("#dock").hidden = true;
  $("#dock").replaceChildren();
  $("#app").classList.remove("docked");
  $("#ask").setAttribute("aria-pressed", "false");
  $("#bell").setAttribute("aria-pressed", "false");
}
export const docked = () => open;

/** The assistant beside the page. Its own page shows the same conversation, so the two are never open together. */
export function assistant() {
  if (open === "assistant") return close();
  if (place() === "assistant") return $("#main textarea").focus();
  const host = el("div", {});
  show("assistant", "assistant", t("nav.assistant"), [bare("edit", t("chat.new"), newChat), bare("external", t("dock.full"), () => go("assistant"))], host);
  mountChat(host, true);
  $("textarea", host).focus();
}
/** Put a question to the assistant beside the page. While it still answers another one, that stays in view. */
export function askFor(question) {
  if (open !== "assistant") assistant();
  if (chatBusy()) return;
  newChat();
  $("#dock textarea").value = question;
  $("#dock .composerfoot .primary").click();
}

const NOTICE = { task: ["task", "bell.task"], draft: ["approvals", "bell.draft"], plan: ["meeting", "bell.plan"], invite: ["meeting", "bell.plan"] };
/** What the person was reminded of and has not dealt with. A row goes when its task is done or its draft decided. */
function notice(n) {
  const [ico, words] = NOTICE[n.kind], task = n.kind === "task" && S.crm.tasks.find(x => x.id === n.id);
  const run = () => n.kind === "draft" ? go("approvals", { id: n.id }) : task ? taskEdit(task) : go("calendar", { day: n.kind === "task" ? n.at.slice(0, 10) : isoDay(new Date(n.at)) });
  const at = n.kind === "task" ? [dayName(n.at.slice(0, 10)), n.at.slice(11)] : n.kind === "draft" ? [] : [when(n.at)];
  const off = n.kind === "task" ? bare("snooze", t("task.putOffOf", { title: n.title }), () => putOff(off, n.id)) : null;
  return el("li", {}, icon(ico, 18), el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: run }, n.title), el("small", {}, [t(words), n.contact, ...at].filter(Boolean).join(" · "))), off);
}
const notices = () => S.crm.notices.length ? el("ul", { className: "rows" }, ...S.crm.notices.map(notice)) : el("p", { className: "quiet" }, t("bell.none"));
export function bell() {
  if (open === "notices") return close();
  show("notices", "bell", t("bell.title"), [bare("settings", t("bell.settings"), () => go("settings", { tab: "reminders" }))], el("div", { className: "look" }, notices()));
  if (unseen()) quiet("see_notices").then(() => { for (const n of S.crm.notices) n.seen = true; counts(); }).catch(() => {});
}
const unseen = () => S.crm?.notices.filter(n => !n.seen).length ?? 0;

/** A quick look at a record beside its list. */
export function look(title, full, ...body) {
  show("look", "eye", title, [], el("div", { className: "look" }, ...body), el("footer", {}, button(t("dock.full"), full, { dark: true, ico: "external" })));
}

/** A page was opened: mark its place, and let go of a panel that belongs to another one. */
export function moved(name, again = false) {
  $$("[data-go]").forEach(b => (b.dataset.go === name ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current")));
  $("#bar").lastChild.setAttribute("aria-current", String(!spots().includes(name)));
  if ((open === "look" && !again) || name === "assistant" || !PLACES.includes(name)) close();
  if (PLACES.includes(name)) keep("place", name);
}
export function counts() {
  const waiting = String(S.crm?.waiting.length || "");
  $$(".count").forEach(c => (c.textContent = waiting));
  $("#bell .num").textContent = unseen() || "";
  $("#bell").setAttribute("aria-label", unseen() ? t("bell.new", { n: unseen() }) : t("bell.title"));
  if (open === "notices") $("#dock .look").replaceChildren(notices());
}

// On a phone the menu is a bar with four places the person picks, and More, which holds everything.
const SPOTS = ["today", "approvals", "contacts", "deals"];
const spots = () => { const mine = (kept("bar") ?? "").split(",").filter(p => PLACES.includes(p)); return mine.length === 4 ? mine : SPOTS; };
const tile = (p, run) => el("button", { type: "button", "data-go": p, ariaCurrent: p === place() ? "page" : null, onclick: run }, el("span", { className: "spot" }, icon(p, 24), count(p)), el("span", {}, t(`nav.${p}`)));
function bar() {
  $("#bar").replaceChildren(...spots().map(p => tile(p, () => go(p))), el("button", { type: "button", "aria-haspopup": "dialog", onclick: more }, el("span", { className: "spot" }, icon("grid", 24)), el("span", {}, t("shell.more"))));
  counts();
}
function more() {
  const d = dialog({ title: t("shell.more"), body: [
    el("div", { className: "tiles" }, ...PLACES.map(p => tile(p, () => { d.close(); go(p); }))),
    el("div", { className: "sheetlines" }, button(t("shell.bar"), arrange, { flat: true, ico: "settings" }), button(t("shortcuts.title"), showShortcuts, { flat: true, ico: "keyboard" }))] });
  counts();
}
/** Choose the four places. A place already in the bar trades its spot. */
function arrange() {
  const now = spots();
  dialog({ title: t("shell.bar"), body: now.map((p, i) => {
    const pick = el("select", { onchange: () => {
      const at = now.indexOf(pick.value);
      if (at >= 0) now[at] = now[i];
      now[i] = pick.value;
      keep("bar", now.join());
      bar();
      arrange();
    } }, ...PLACES.map(x => el("option", { value: x, selected: x === p }, t(`nav.${x}`))));
    return el("label", { className: "field" }, el("span", {}, t("shell.spot", { n: i + 1 })), pick);
  }) });
}

export function build() {
  const slim = on => { $("#app").classList.toggle("slim", on); keep("slim", on ? "1" : ""); narrow.setAttribute("aria-expanded", String(!on)); };
  const narrow = bare("list", t("shell.narrow"), () => slim(!$("#app").classList.contains("slim")));
  $(".menutop").append(narrow);
  slim(kept("slim") === "1");
  $("#nav").append(...GROUPS.map(([group, places]) => el("div", { role: "group", ariaLabel: group ? t(`nav.group.${group}`) : null }, group ? el("small", { ariaHidden: "true" }, t(`nav.group.${group}`)) : null,
    ...places.map(p => el("button", { type: "button", "data-go": p, title: t("nav.withKey", { label: t(`nav.${p}`), key: PLACES.indexOf(p) + 1 }), onclick: () => { $("#live").textContent = ""; go(p); } },
      icon(p, 21), el("span", { className: "place" }, t(`nav.${p}`)), count(p))))));
  const add = button(el("span", {}, t("shell.add")), () => menu(add, adding()), { dark: true, ico: "add", title: t("shell.add") });
  $("#top").append(
    el("button", { type: "button", className: "finding", onclick: find, title: t("find.title") }, icon("search", 18), el("span", { className: "grow" }, t("find.hint")), el("kbd", {}, "Ctrl K")),
    el("span", { className: "grow" }), add, el("button", { type: "button", id: "bell", className: "flat", title: t("bell.title"), "aria-pressed": "false", onclick: bell }, icon("bell", 20), el("b", { className: "num" })), bare("help", t("shortcuts.title"), showShortcuts),
    el("button", { type: "button", id: "ask", title: t("nav.assistant"), "aria-pressed": "false", onclick: assistant }, icon("assistant", 20), el("span", {}, t("nav.assistant"))));
  bar();
}
