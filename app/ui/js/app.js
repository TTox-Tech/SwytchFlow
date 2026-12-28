// SwytchFlow desktop shell: the menu, the first-run gates and the keyboard. Screens live in their own files.
import { $, $$, el, icon, button, listen, say, dialog, quiet } from "./ui.js";
import { S, load, loadSettings, needsPerson } from "./state.js";
import { locked, business } from "./screens/setup.js";
import signin from "./screens/signin.js";
import today from "./screens/today.js";
import contacts from "./screens/contacts.js";
import deals from "./screens/deals.js";
import approvals from "./screens/approvals.js";
import assistant, { newChat } from "./screens/assistant.js";
import apps from "./screens/apps.js";
import settings from "./screens/settings.js";
import { autoStartHermes, chatOn } from "./gateway.js";
import { t, applyStrings } from "./strings.js";

const PLACES = ["today", "contacts", "deals", "approvals", "assistant", "apps", "settings"];
const SCREENS = { locked, business, signin, today, contacts, deals, approvals, assistant, apps, settings };
// Pages that come before the app: no menu, no shortcuts.
const GATES = ["locked", "business", "signin"];
let current = null, shown = {};

export async function go(name, opts = {}) {
  const screen = SCREENS[name];
  if (!screen) return;
  current = name;
  shown = opts;
  // The screen lives in the address, so a reload (F5, Ctrl+R) comes back here.
  const route = `#/${name}`;
  if (location.hash !== route) history.replaceState(null, "", route);
  $("#app").classList.toggle("gate", GATES.includes(name));
  $$("#nav button").forEach(b => (b.dataset.go === name ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current")));
  // Each render gets its own box. If another go() starts before this one finishes, this box is
  // already detached, so a slow render can't add a second copy of a screen.
  const main = $("#main"), box = el("div", { className: "screen" });
  main.replaceChildren(box);
  await screen.render(box, opts);
  if (!box.isConnected) return;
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

export function counts() {
  const waiting = S.crm?.drafts.filter(needsPerson).length ?? 0;
  const c = $("#nav .count");
  if (c) c.textContent = waiting ? String(waiting) : "";
}

function buildChrome() {
  applyStrings();
  $("#nav").append(...PLACES.map((place, i) => {
    const label = t(`nav.${place}`);
    return el("button", { type: "button", "data-go": place, title: t("nav.withKey", { label, key: i + 1 }), onclick: () => { $("#live").textContent = ""; go(place); } }, icon(place, 20), el("span", { className: "place" }, label),
      place === "approvals" ? el("span", { className: "count", title: t("nav.waiting") }) : null);
  }));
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
    if (["today", "contacts", "deals", "approvals"].includes(current)) return await refresh();
    await load();
    counts();
  } catch { /* the next change, or the next click, says why */ }
}
listen("crm-changed", follow);
document.addEventListener("focusout", () => { if (late) setTimeout(() => { if (late) follow(); }, 200); });

const SHORTCUTS = [["Alt+1 … Alt+7", "places"], ["Ctrl+N", "newChat"], ["Escape", "escape"], ["?", "list"]];
export function showShortcuts() {
  const d = dialog({ title: t("shortcuts.title"), body: [el("div", { className: "shortcuts" }, ...SHORTCUTS.flatMap(([k, v]) => [el("kbd", {}, k), el("span", {}, t(`shortcuts.${v}`))])),
    el("p", { className: "quiet small" }, t("shortcuts.never"))], actions: [button(t("page.close"), () => d.close())] });
}
document.addEventListener("keydown", ev => {
  if ($("#app").classList.contains("gate") || $("dialog[open]")) return;
  const typing = ev.target.closest("input, textarea, select");
  if (ev.altKey && !ev.ctrlKey && !ev.metaKey && /^[1-7]$/.test(ev.key)) { ev.preventDefault(); return go(PLACES[ev.key - 1]); }
  if ((ev.ctrlKey || ev.metaKey) && !ev.shiftKey && ev.key.toLowerCase() === "n" && chatOn()) {
    ev.preventDefault();
    newChat();
    return go("assistant").then(() => $("#main textarea")?.focus());
  }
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
  return go(PLACES.includes(routed) ? routed : "today");
}
buildChrome();
start();
