// Today: what needs you, what is due, what is going cold, and what changed (by you or by the
// assistant), with Undo.
import { el, icon, button, confirm, head, moneys, quiet, say, today, when } from "../ui.js";
import { S, keep, kept, stageOf } from "../state.js";
import { done, go, refresh } from "../app.js";
import { askFor } from "../frame.js";
import { taskEdit, taskForm, taskList } from "../tasks.js";
import { addContact } from "./contacts.js";
import { days } from "./deals.js";
import { t, plural } from "../strings.js";

let more = false;  // the longer list of changes stays open while the app is

function changes(list) {
  if (!list.length) return el("p", { className: "quiet" }, t("history.none"));
  return el("ul", { className: "rows" }, ...list.map(c => el("li", {}, icon(c.by === "agent" ? "assistant" : "person", 18), el("div", { className: "grow" }, el("div", {}, c.what), el("small", {}, `${t(`by.${c.by}`)}, ${when(c.at)}`)),
    c.undone ? el("small", {}, t("history.undone")) : button(t("history.undo"), () => confirm({ title: t("history.undoTitle"), text: c.what, note: t("history.undoText"), yes: t("history.undo"), run: async () => {
      say(await quiet("undo_change", { seq: c.seq }));
      await refresh();
    } }), { flat: true, ico: "undo", title: t("history.undoOf", { what: c.what }) }))));
}

/** What waits for a person, first in the list and first on the page. */
function queue(drafts) {
  return el("section", { className: "needs" }, el("div", { className: "sectionhead" }, el("h2", {}, plural("today.waiting", drafts.length)), button(t("today.look"), () => go("approvals"), { primary: true })),
    el("ul", { className: "rows" }, ...drafts.slice(0, 4).map(d => el("li", {}, icon(d.action.kind === "email" ? "email" : "meeting", 20),
      el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("approvals", { id: d.id }) }, d.action.subject ?? d.action.title), el("small", {}, d.contact)),
      el("small", {}, t(`draft.from.${d.by}`))))));
}

/** The open tasks in the order they matter: late, today, then the rest. They come sorted. */
function work(tasks) {
  const now = today(), part = x => !x.due ? "someday" : x.due < now ? "late" : x.due === now ? "now" : "next";
  if (!tasks.length) return [el("p", { className: "quiet" }, t("task.none"))];
  return ["late", "now", "next", "someday"].flatMap(p => {
    const these = tasks.filter(x => part(x) === p);
    return these.length ? [el("h3", { className: p === "late" ? "bad" : "" }, `${t(`today.${p}`)} (${these.length})`), taskList(these, "")] : [];
  });
}

/** Deals that stayed in one step for too long, each with a next step one click away. */
const cold = deals => el("section", {}, el("h2", {}, t("today.cold")), el("ul", { className: "rows" }, ...deals.map(d => el("li", {}, icon("clock", 18),
  el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("deals", { id: d.id }) }, d.title), el("small", {}, [d.contact, plural("today.still", days(d), { step: stageOf(d)?.name })].filter(Boolean).join(" · "))),
  button(t("today.plan"), () => taskEdit(null, { title: t("today.follow", { deal: d.title }), due: today(), deal_id: d.id }), { flat: true, title: t("today.planOf", { deal: d.title }) })))));

/** Open deals by step. The bar counts deals: amounts in different currencies are never added. */
function pipeline() {
  const stages = S.crm.business.stages.filter(s => s.outcome === "open").map(s => {
    const [count, value] = S.crm.summary.stages[s.id] ?? [0, {}];
    return { name: s.name, count, value: moneys(value) };
  });
  const most = Math.max(1, ...stages.map(s => s.count)), won = S.crm.summary;
  return el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("today.pipeline")), button(t("today.board"), () => go("deals"), { flat: true })),
    el("p", { className: "sum" }, moneys(won.open_value) || t("today.noValue"), el("small", {}, plural("today.openDeals", won.open_deals))),
    el("ul", { className: "pipe" }, ...stages.map(s => {
      const bar = el("span", { className: "bar", ariaHidden: "true" });
      bar.style.width = `${(s.count / most) * 100}%`;
      return el("li", { className: s.count ? "" : "none" }, el("span", {}, s.name, s.count ? el("small", {}, ` ${plural("today.deals", s.count)}`) : null), el("span", { className: "num" }, s.value || (s.count ? "" : "0")), el("span", { className: "track" }, bar));
    })),
    won.won_deals ? el("p", { className: "small ok" }, t("today.wonLine", { value: moneys(won.won_value) || plural("today.deals", won.won_deals) })) : null);
}

/** Only the assistant with the CRM's tools can read the day. */
const brief = () => el("section", {}, el("h2", {}, t("brief.title")), el("p", { className: "quiet small" }, t("brief.text")), button(t("brief.write"), () => askFor(t("brief.ask")), { ico: "assistant" }));

/** What is left to set up. A step is done when the thing itself is there. Gone for good once all are, or when it is put away. */
function steps() {
  const s = S.crm.summary, d = S.doctor ?? {}, mine = s.samples ? 6 : 0;
  const all = [["people", s.contacts > mine, () => go("import")], ["deal", s.open_deals + s.won_deals > mine, () => go("deals")], ["agent", S.assistant !== "none", () => go("settings", { tab: "agent" })],
    ["swytchcode", !!(d.session || d.token || d.environment), () => go("signin")], ["backup", kept("backedUp") === "yes", () => go("settings", { tab: "data" })]];
  const ready = all.filter(x => x[1]).length;
  if (kept("steps") === "away" || ready === all.length) return "";
  return el("section", { className: "steplist" }, el("div", { className: "sectionhead" }, el("h2", {}, t("steps.title")), el("small", {}, t("steps.of", { n: ready, all: all.length })), button(t("steps.hide"), () => { keep("steps", "away"); refresh(); }, { flat: true })),
    el("ul", { className: "rows" }, ...all.map(([key, ok, run]) => el("li", { className: ok ? "ready" : "" }, icon(ok ? "check" : "right", 18), el("div", { className: "grow" }, ok ? el("span", {}, t(`steps.${key}`), el("span", { className: "sr" }, ` (${t("steps.done")})`)) : el("button", { type: "button", className: "link rowname", onclick: run }, t(`steps.${key}`)), ok ? null : el("small", {}, t(`steps.${key}Text`)))))));
}

const clearSamples = () => confirm({ title: t("sample.clear"), text: t("sample.clearText"), yes: t("sample.clear"), run: async () => { await quiet("clear_samples"); await done(); } });
const sample = () => el("p", { className: "samplenote" }, icon("play", 18), el("span", { className: "grow" }, t("sample.here")), button(t("sample.clear"), clearSamples));

const STUCK = { filter: { any: false, rules: [{ field: "outcome", op: "is", value: "open" }, { field: "stuck", op: "is", value: "yes" }] }, limit: 5 };
export default {
  async render(main) {
    const s = S.crm.summary, waiting = S.crm.waiting;
    const [history, still] = await Promise.all([quiet("crm_history", { limit: more ? 100 : 6 }).catch(() => []), s.open_deals ? quiet("crm_deals", { query: STUCK }).then(p => p.rows).catch(() => []) : []]);
    const date = new Date().toLocaleDateString([], { weekday: "long", day: "numeric", month: "long" });
    main.append(head(t("today.title"), date, button(t("contact.add"), () => addContact(), { dark: true, ico: "add" })));
    if (s.samples) main.append(sample());
    main.append(el("div", { className: "desk" },
      el("div", { className: "stack" }, waiting.length ? queue(waiting) : "",
        !s.contacts ? el("section", { className: "start" }, icon("lead", 32), el("h2", {}, t("today.start")), el("p", { className: "quiet" }, t("today.startText")), button(t("import.title"), () => go("import"), { ico: "upload" })) : "",
        el("section", { className: "work" }, el("div", { className: "sectionhead" }, el("h2", {}, t("today.tasks")), button(t("today.calendar"), () => go("calendar"), { flat: true })), taskForm(), ...work(S.crm.tasks)),
        still.length ? cold(still) : ""),
      el("div", { className: "stack side" }, steps(), S.assistant === "hermes" && s.contacts ? brief() : "", s.contacts ? pipeline() : "",
        el("section", {}, el("h2", {}, t("history.title")), changes(history),
          history.length >= 6 && !more ? button(t("history.more"), () => { more = true; refresh(); }, { flat: true }) : null))));
  },
};
