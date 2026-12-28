// Today: what needs you, what is due, and what changed (by you or by the assistant), with Undo.
import { el, button, busy, confirm, dayName, head, metrics, moneys, n, notice, quiet, say, today, when } from "../ui.js";
import { S, contactOf, dealOf, needsPerson } from "../state.js";
import { go, refresh } from "../app.js";
import { addContact } from "./contacts.js";
import { t, plural } from "../strings.js";

let more = false;  // the longer list of changes stays open while the app is

/** Tasks as rows with a tick box. Used here and on a contact. */
export function taskList(tasks, empty) {
  if (!tasks.length) return el("p", { className: "quiet" }, empty);
  const now = today();
  return el("ul", { className: "rows" }, ...tasks.map(x => {
    const box = el("input", { type: "checkbox", checked: x.done, ariaLabel: t(x.done ? "task.reopen" : "task.finish", { title: x.title }), onchange: async () => {
      box.disabled = true;
      try { await quiet("finish_task", { id: x.id, done: box.checked }); await refresh(); } catch (e) { box.disabled = false; box.checked = x.done; say(String(e), true); }
    } });
    const who = contactOf(x.contact_id), deal = dealOf(x.deal_id);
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
  return el("ul", { className: "rows" }, ...list.map(c => el("li", {}, el("div", { className: "grow" }, el("div", {}, c.what), el("small", {}, `${t(`by.${c.by}`)}, ${when(c.at)}`)),
    c.undone ? el("small", {}, t("history.undone")) : button(t("history.undo"), () => confirm({ title: t("history.undoTitle"), text: c.what, note: t("history.undoText"), yes: t("history.undo"), run: async () => {
      say(await quiet("undo_change", { seq: c.seq }));
      await refresh();
    } }), { flat: true, title: t("history.undoOf", { what: c.what }) }))));
}

export default {
  async render(main) {
    const s = S.crm.summary, waiting = S.crm.drafts.filter(needsPerson).length;
    const history = await quiet("crm_history", { limit: more ? 100 : 8 }).catch(() => []);
    const open = S.crm.tasks.filter(x => !x.done);
    main.append(head(t("today.title"), S.crm.business.name, button(t("contact.add"), () => addContact(), { primary: !waiting })));
    if (waiting) main.append(notice(plural("today.waiting", waiting), "warn", button(t("today.look"), () => go("approvals"), { primary: true })));
    if (!s.contacts) main.append(el("div", { className: "box start" }, el("h2", {}, t("today.start")), el("p", { className: "quiet" }, t("today.startText"))));
    else main.append(metrics([[t("today.contacts"), n(s.contacts)], [t("today.open"), n(s.open_deals)], [t("today.value"), moneys(s.open_value) || t("today.noValue")], [t("today.won"), moneys(s.won_value) || n(s.won_deals)]]));
    main.append(el("div", { className: "twocol wide" },
      el("section", {}, el("h2", {}, t("today.tasks")), taskForm(), taskList(open, t("task.none"))),
      el("section", {}, el("h2", {}, t("history.title")), changes(history),
        history.length >= 8 && !more ? button(t("history.more"), () => { more = true; refresh(); }, { flat: true }) : null)));
  },
};
