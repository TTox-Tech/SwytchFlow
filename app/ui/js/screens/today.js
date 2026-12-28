// Today: what needs you, what is due, and what changed (by you or by the assistant), with Undo.
import { el, icon, button, busy, confirm, dayName, head, moneys, quiet, say, today, when } from "../ui.js";
import { S, contactOf, dealOf, needsPerson } from "../state.js";
import { go, refresh } from "../app.js";
import { addContact } from "./contacts.js";
import { t, plural } from "../strings.js";

let more = false;  // the longer list of changes stays open while the app is

/** Tasks as rows with a tick box. Used here and on a contact. */
export function taskList(tasks, empty, onContact = false) {
  if (!tasks.length) return el("p", { className: "quiet" }, empty);
  const now = today();
  return el("ul", { className: "rows" }, ...tasks.map(x => {
    const box = el("input", { type: "checkbox", checked: x.done, ariaLabel: t(x.done ? "task.reopen" : "task.finish", { title: x.title }), onchange: async () => {
      box.disabled = true;
      try { await quiet("finish_task", { id: x.id, done: box.checked }); await refresh(); } catch (e) { box.disabled = false; box.checked = x.done; say(String(e), true); }
    } });
    const who = onContact ? null : contactOf(x.contact_id), deal = dealOf(x.deal_id);
    return el("li", { className: x.done ? "done" : "" }, box,
      el("div", { className: "grow" }, el("div", {}, x.title), who || deal ? el("small", {}, [who?.name, deal?.title].filter(Boolean).join(" · ")) : null),
      x.due ? el("small", { className: !x.done && x.due < now ? "bad" : "" }, !x.done && x.due < now ? t("task.late", { day: dayName(x.due) }) : x.due === now ? t("task.today") : dayName(x.due)) : null);
  }));
}

/** One line to add a task: what, and by when. */
export function taskForm(link = {}) {
  const title = el("input", { type: "text", placeholder: t("task.what"), ariaLabel: t("task.what"), maxLength: 200 });
  // An empty date field shows today's date in some webviews, so it is a date field only while in use.
  const due = el("input", { type: "text", className: "due", placeholder: t("task.due"), ariaLabel: t("task.due"), onfocus: () => { due.type = "date"; }, onblur: () => { if (!due.value) due.type = "text"; } });
  const add = button(t("task.add"), ev => busy(ev.currentTarget, async () => {
    if (!title.value.trim()) return title.focus();
    try { await quiet("add_task", { input: { title: title.value, due: due.value, ...link } }); } catch (e) { return say(String(e), true); }
    await refresh();
    document.querySelector(".taskform input")?.focus();
  }));
  title.onkeydown = ev => { if (ev.key === "Enter") add.click(); };
  return el("div", { className: "taskform" }, title, due, add);
}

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
      el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("approvals", { id: d.id }) }, d.action.subject ?? d.action.title), el("small", {}, contactOf(d.contact_id)?.name ?? "")),
      el("small", {}, t(`draft.from.${d.by}`))))));
}

/** Open deals by step. The bar counts deals: amounts in different currencies are never added. */
function pipeline() {
  const stages = S.crm.business.stages.filter(s => s.outcome === "open").map(s => {
    const here = S.crm.deals.filter(d => d.stage === s.id), sum = {};
    for (const d of here) if (d.amount != null) sum[d.currency] = (sum[d.currency] ?? 0) + d.amount;
    return { name: s.name, count: here.length, value: moneys(sum) };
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

export default {
  async render(main) {
    const s = S.crm.summary, waiting = S.crm.drafts.filter(needsPerson);
    const history = await quiet("crm_history", { limit: more ? 100 : 6 }).catch(() => []);
    const open = S.crm.tasks.filter(x => !x.done);
    const date = new Date().toLocaleDateString([], { weekday: "long", day: "numeric", month: "long" });
    main.append(head(t("today.title"), date, button(t("contact.add"), () => addContact(), { primary: !waiting.length, ico: "add" })));
    main.append(el("div", { className: "desk" },
      el("div", { className: "stack" }, waiting.length ? queue(waiting) : "",
        !s.contacts ? el("section", { className: "start" }, icon("lead", 32), el("h2", {}, t("today.start")), el("p", { className: "quiet" }, t("today.startText"))) : "",
        el("section", {}, el("h2", {}, t("today.tasks")), taskForm(), taskList(open, t("task.none")))),
      el("div", { className: "stack side" }, s.contacts ? pipeline() : "",
        el("section", {}, el("h2", {}, t("history.title")), changes(history),
          history.length >= 6 && !more ? button(t("history.more"), () => { more = true; refresh(); }, { flat: true }) : null))));
  },
};
