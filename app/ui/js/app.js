// SwytchFlow desktop shell: the menu, the first-run gates and the keyboard. Screens live in their own files.
import { $, blank, el, icon, button, listen, say, dialog, quiet } from "./ui.js";
import { S, kept, load, loadSettings } from "./state.js";
import { locked, business } from "./screens/setup.js";
import signin from "./screens/signin.js";
import today from "./screens/today.js";
import calendar from "./screens/calendar.js";
import contacts from "./screens/contacts.js";
import companies from "./screens/companies.js";
import deals from "./screens/deals.js";
import approvals from "./screens/approvals.js";
import assistant, { newChat, leaveFocus } from "./screens/assistant.js";
import apps from "./screens/apps.js";
import settings from "./screens/settings.js";
import bring, { begin } from "./screens/import.js";
import { PLACES, assistant as panel, build, close, counts, docked, find, moved } from "./frame.js";
import { autoStartHermes, chatOn } from "./gateway.js";
import { t, applyStrings } from "./strings.js";

const SCREENS = { locked, business, signin, today, calendar, contacts, companies, deals, approvals, assistant, apps, settings, begin, import: bring };
// Pages that come before the app: no menu, no shortcuts.
const GATES = ["locked", "business", "signin", "begin"];
let current = null, shown = {};
export const place = () => current;

export async function go(name, opts = {}) {
  const screen = SCREENS[name];
  if (!screen) return;
  leaveFocus();
  current = name;
  shown = opts;
  // The screen lives in the address, so a reload (F5, Ctrl+R) comes back here.
  const route = `#/${name}`;
  if (location.hash !== route) history.replaceState(null, "", route);
  $("#app").classList.toggle("gate", GATES.includes(name));
  moved(name, opts.focus === false);
  // Each render gets its own box. If another go() starts before this one finishes, this box is
  // already detached, so a slow render can't add a second copy of a screen.
  const main = $("#main"), box = el("div", { className: "screen" }), at = opts.focus === false ? main.scrollTop : 0;
  main.replaceChildren(box);
  // A page that takes a moment says so, and one that fails says why.
  const slow = setTimeout(() => { if (!box.childElementCount) box.append(el("p", { className: "quiet opening", role: "status" }, t("page.opening"))); }, 300);
  try {
    await screen.render(box, opts);
    box.querySelector(".opening")?.remove();
  } catch (e) {
    box.replaceChildren(blank("alert", t("page.failed"), String(e?.message ?? e), button(t("page.again"), () => go(name, opts))));
  }
  clearTimeout(slow);
  if (!box.isConnected) return;
  main.scrollTop = at;
  counts();
  $("#whose").replaceChildren(...(S.crm?.business ? [el("strong", {}, S.crm.business.name), el("small", {}, icon("lock", 14), t("shell.local"))] : []));
  document.title = `${$("#screen-title")?.textContent ?? "SwytchFlow"} · SwytchFlow`;
  if (opts.focus !== false) main.focus({ preventScroll: true });
}

/** Read the records again and draw the open screen from them. */
export async function refresh(opts = {}) {
  await load();
  return go(current, { ...shown, ...opts, focus: false });
}

/** After a change: draw the page again, say what was done, and offer to take it back. */
export async function done(opts = {}, name = current) {
  await load();
  await go(name, { ...shown, ...opts, focus: false });
  const [last] = await quiet("crm_history", { limit: 1 });
  if (last?.by !== "person" || last.undoes) return;
  say(last.what, false, { label: t("history.undo"), ico: "undo", run: async () => {
    try { say(await quiet("undo_change", { seq: last.seq })); } catch (e) { return say(String(e), true); }
    await refresh();
  } });
}

// The assistant works in the same CRM, so a change can come from outside this window. Nothing is
// redrawn under an open dialog, a field in use, or the chat (which has its own live view).
let late = false;
const inUse = () => !!$("dialog[open]") || !!document.activeElement?.closest?.("#main input:not([type=checkbox]), #main textarea, #main select");
async function follow() {
  if (GATES.includes(current) || !S.crm) return;
  if (inUse()) { late = true; return; }
  late = false;
  try {
    if (["today", "calendar", "contacts", "companies", "deals", "approvals"].includes(current)) return await refresh();
    await load();
    counts();
  } catch { /* the next change, or the next click, says why */ }
}
listen("crm-changed", follow);
document.addEventListener("focusout", () => { if (late) setTimeout(() => { if (late) follow(); }, 200); });

const SHORTCUTS = [["Ctrl+K", "find"], ["Alt+1 … Alt+9", "places"], ["Ctrl+J", "panel"], ["Ctrl+N", "newChat"], ["Escape", "escape"], ["?", "list"]];
export function showShortcuts() {
  const d = dialog({ title: t("shortcuts.title"), body: [el("div", { className: "shortcuts" }, ...SHORTCUTS.flatMap(([k, v]) => [el("kbd", {}, k), el("span", {}, t(`shortcuts.${v}`))])),
    el("p", { className: "quiet small" }, t("shortcuts.never"))], actions: [button(t("page.close"), () => d.close())] });
}
document.addEventListener("keydown", ev => {
  if ($("#app").classList.contains("gate") || $("dialog[open]")) return;
  const typing = ev.target.closest("input, textarea, select");
  if (ev.altKey && !ev.ctrlKey && !ev.metaKey && /^[1-9]$/.test(ev.key)) { ev.preventDefault(); return go(PLACES[ev.key - 1]); }
  if ((ev.ctrlKey || ev.metaKey) && !ev.shiftKey && ev.key.toLowerCase() === "n" && chatOn()) {
    ev.preventDefault();
    newChat();
    return go("assistant").then(() => $("#main textarea")?.focus());
  }
  if ((ev.ctrlKey || ev.metaKey) && !ev.shiftKey && "kj".includes(ev.key.toLowerCase())) { ev.preventDefault(); return ev.key.toLowerCase() === "k" ? find() : panel(); }
  if (ev.key === "Escape" && $("#app").classList.contains("agent-view") && !$("[popover]:popover-open")) {
    ev.preventDefault();
    return $(".viewtoggle[aria-pressed=true]")?.click();
  }
  if (ev.key === "Escape" && docked() && !$("[popover]:popover-open")) return close();
  if (ev.key === "?" && !typing) { ev.preventDefault(); showShortcuts(); }
});
window.addEventListener("unhandledrejection", e => { e.preventDefault(); if (!$("#live").textContent) say(String(e.reason), true); });

/** Open the app where it should start. Contacts and deals need no sign-in: they stay on this computer. */
export async function start() {
  const routed = location.hash.replace(/^#\//, "");
  S.doctor = await quiet("doctor").catch(() => ({}));
  if (S.doctor.locked) return go("locked");
  try { await load(); } catch (e) { return go("locked", { why: String(e) }); }
  if (!S.crm.business) return go("business");
  await loadSettings();
  autoStartHermes();
  return go([routed, kept("place")].find(p => PLACES.includes(p)) ?? "today");
}
applyStrings();
build();
start();
