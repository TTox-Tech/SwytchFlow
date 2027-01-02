// Swytchcode calls this month against the plan's limit: one small indicator, shown once
// on each screen that spends calls. A click opens the details. Reading it spends no call.
import { invoke } from "./vendor/tauri/core.js";
import { icon, el, n, listen, quiet } from "./ui.js";
import { S } from "./state.js";
import { AGENTS, modelName } from "./gateway.js";
import { t, plural } from "./strings.js";

const NEAR = 80;  // percent
let now = null, asked = 0, timer = 0;
const painters = new Set();

/** Read it again. Asked for often, so at most every 3 seconds, with a last read after a burst. */
export function readUsage() {
  const wait = asked + 3000 - Date.now();
  if (wait > 0) { timer ||= setTimeout(() => { timer = 0; readUsage(); }, wait); return Promise.resolve(now); }
  asked = Date.now();
  // Not through ui.js: this is not something the person did, so it stays out of the activity list.
  return invoke("swytchcode_usage").catch(() => null).then(m => {
    if (m) { now = m; for (const p of [...painters]) p(); }
    return now;
  });
}
listen("crm-changed", () => { if (painters.size) readUsage(); });
listen("chat-live", ({ payload }) => { if (payload.kind === "tool" && payload.status !== "running") readUsage(); });

const share = m => !m.limit ? null : m.reached ? 100 : Math.min(100, Math.floor(m.used / m.limit * 100));
const left = m => m.reached ? 0 : Math.max(0, m.limit - m.used);
const day = (month, add) => new Date(Date.UTC(+month.slice(0, 4), +month.slice(5) - 1 + add, 1));
const named = (at, how) => at.toLocaleDateString("en-GB", { timeZone: "UTC", ...how });
export const usageOf = m => m.limit ? t("usage.of", { used: n(m.used), limit: n(m.limit) }) : plural("usage.calls", m.used, { n: n(m.used) });
export const usageNote = m => [m.plan ? t("usage.plan", { plan: m.plan }) : "", m.limit ? t("usage.here", { n: n(m.here) }) : t("usage.noLimit"),
  t("usage.restarts", { day: named(day(m.month, 1), { day: "numeric", month: "long" }) })].filter(Boolean).join(" ");
function ring(pct) {
  const svg = (tag, a, ...kids) => { const s = document.createElementNS("http://www.w3.org/2000/svg", tag); for (const [k, v] of Object.entries(a)) s.setAttribute(k, v); s.append(...kids); return s; };
  const c = { cx: 8, cy: 8, r: 6, fill: "none", "stroke-width": 2.5, pathLength: 100 };
  return svg("svg", { width: 16, height: 16, viewBox: "0 0 16 16", "aria-hidden": "true" },
    svg("circle", { ...c, class: "rest" }), svg("circle", { ...c, class: "used", "stroke-dasharray": `${pct} 100`, transform: "rotate(-90 8 8)" }));
}

let ids = 0;
/** The indicator. */
export function usageMeter(chat = false) {
  const provider = el("span", { className: "quiet small" });
  const ai = chat && AGENTS[S.assistant] ? el("section", { className: "engineusage" },
    el("strong", { className: "row" }, icon("computeUnit", 18), t("view.ai")),
    el("p", {}, AGENTS[S.assistant], " · ", provider),
    el("p", { className: "quiet small" }, t("view.unknown")),
    el("p", { className: "quiet small" }, t("view.note"))) : null;
  const readModel = async () => {
    const which = S.assistant;
    if (!ai) return;
    provider.textContent = t("view.providerUnknown");
    if (which !== "hermes") return;
    const h = await quiet("hermes_status").catch(() => null);
    if (h && which === S.assistant) provider.textContent = modelName(h);
  };
  const box = el("div", { className: "usage", hidden: true });
  const pop = el("div", { className: "usagepop", id: `usage-${++ids}`, role: "dialog", ariaLabel: t("usage.title") });
  pop.popover = "auto";
  const btn = el("button", { type: "button", className: "flat" });
  btn.popoverTargetElement = pop;
  pop.addEventListener("beforetoggle", ev => {
    if (ev.newState !== "open") return;
    // Open to the side with room, lined up with the indicator.
    readModel();
    const r = btn.getBoundingClientRect(), up = r.top > innerHeight / 2;
    Object.assign(pop.style, { top: up ? "auto" : `${r.bottom + 6}px`, bottom: up ? `${innerHeight - r.top + 6}px` : "auto", right: `${Math.max(12, innerWidth - r.right)}px` });
    readUsage();
  });
  const paint = () => {
    if (!now) {
      if (ai) {
        box.hidden = false;
        btn.replaceChildren(icon("computeUnit", 17), t("view.meter"));
        btn.setAttribute("aria-label", t("view.more"));
        pop.replaceChildren(el("strong", {}, t("usage.title")), el("p", {}, t("view.noReading")), ai);
      }
      return;
    }
    const pct = share(now), state = pct === null ? "" : pct >= 100 ? "full" : pct >= NEAR ? "near" : "";
    const short = pct === null ? usageOf(now) : `${pct}%`;
    box.hidden = false;
    box.dataset.state = state;
    btn.replaceChildren(pct === null ? icon("viewMeter", 18) : ring(pct),
      el("span", {}, chat ? t("view.meter") : t("usage.short", { value: short })));
    btn.setAttribute("aria-label", (chat ? t("view.meter") + ". " : "") + t("usage.label", { value: pct === null ? short : `${short}, ${usageOf(now)}` }));
    pop.replaceChildren(el("div", { className: "usagehead" }, el("strong", {}, t("usage.title")), el("span", { className: "quiet" }, named(day(now.month, 0), { month: "long" }))),
      el("p", { className: "num" }, usageOf(now), pct === null ? "" : el("span", { className: "quiet" }, ` ${t("usage.left", { n: n(left(now)) })}`)),
      pct === null ? "" : el("div", { className: "track", ariaHidden: "true" }, el("div", { className: "fill", style: `width:${pct}%` })),
      state ? el("p", { className: state === "full" ? "bad" : "warn" }, t(state === "full" ? "usage.full" : "usage.near")) : "",
      el("p", { className: "quiet small" }, usageNote(now)), now.limit ? el("p", { className: "quiet small" }, t("usage.daily")) : "", ai);
  };
  // Kept while on the page. A screen that is gone drops out at the next change.
  let shown = false;
  const tracked = () => { if (box.isConnected) shown = true; else if (shown) return painters.delete(tracked); paint(); };
  painters.add(tracked);
  box.append(btn, pop);
  paint();
  readUsage();
  return box;
}
