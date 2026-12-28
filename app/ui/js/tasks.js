// Tasks as rows, the one line and the form that write them, and putting them off. Used on Today,
// on a contact and on a deal.
import { el, icon, addDays, button, busy, dayName, form, isoDay, quiet, say, today, two } from "./ui.js";
import { done, refresh } from "./app.js";
import { menu } from "./frame.js";
import { t } from "./strings.js";

const KINDS = { "": "task", call: "call", email: "email", meeting: "meeting" };
export const taskIcon = x => KINDS[x.kind] ?? "task";
const REPEATS = ["", "day", "weekday", "week", "two_weeks", "month", "quarter", "year"];

const change = async (id, input) => {
  try { await quiet("change_task", { id, change: input }); await done(); } catch (e) { say(String(e), true); }
};

/** Put a task off, from wherever it is shown. `more` are other things to do with it. */
export function putOff(opener, id, ...more) {
  const soon = new Date(Date.now() + 36e5);
  menu(opener, [["clock", t("task.hour"), () => change(id, { due: isoDay(soon), time: `${two(soon.getHours())}:${two(soon.getMinutes())}` })],
    ["snooze", t("task.tomorrow"), () => change(id, { due: addDays(today(), 1) })], ["calendar", t("task.nextWeek"), () => change(id, { due: addDays(today(), 7) })], ...more]);
}

/** Write a task down, or change the one given. `start` fills in a new one. */
export function taskEdit(x, start = {}) {
  const was = x ?? { title: "", due: "", time: "", kind: "", important: false, note: "", repeats: "", ...start };
  form({ title: t(x ? "task.edit" : "task.new"), yes: t(x ? "page.save" : "task.add"), note: x?.repeats ? t("task.onlyThis") : null,
    fields: [{ key: "title", label: t("task.what"), value: was.title }, { key: "due", label: t("task.due"), type: "date", value: was.due }, { key: "time", label: t("task.time"), type: "time", value: was.time },
      { key: "repeats", label: t("task.repeats"), value: was.repeats, options: REPEATS.map(r => [r, t(`task.every.${r || "never"}`)]) }, { key: "kind", label: t("task.kind"), value: was.kind, options: Object.keys(KINDS).map(k => [k, t(`task.kind.${k || "any"}`)]) },
      { key: "important", label: t("task.important"), type: "checkbox", value: was.important }, { key: "note", label: t("task.note"), rows: 3, value: was.note }],
    save: async v => {
      if (x) await quiet("change_task", { id: x.id, change: Object.fromEntries(Object.entries(v).filter(([k, now]) => now !== was[k])) });
      else await quiet("add_task", { input: { ...v, ...(start.contact_id ? { contact_id: start.contact_id } : {}), ...(start.deal_id ? { deal_id: start.deal_id } : {}) } });
      await done();
    } });
}

/** When it is due, in words. */
const dueText = (x, now) => [!x.done && x.due < now ? t("task.late", { day: dayName(x.due) }) : x.due === now ? t("task.today") : dayName(x.due), x.time].filter(Boolean).join(", ");

export function taskList(tasks, empty, onContact = false) {
  if (!tasks.length) return el("p", { className: "quiet" }, empty);
  const now = today();
  return el("ul", { className: "rows" }, ...tasks.map(x => {
    const box = el("input", { type: "checkbox", checked: x.done, ariaLabel: t(x.done ? "task.reopen" : "task.finish", { title: x.title }), onchange: async () => {
      box.disabled = true;
      try { await quiet("finish_task", { id: x.id, done: box.checked }); await done(); } catch (e) { box.disabled = false; box.checked = x.done; say(String(e), true); }
    } });
    const about = [...(onContact ? [] : [x.contact, x.deal]), x.repeats ? t(`task.every.${x.repeats}`) : ""].filter(Boolean).join(" · ");
    const off = x.done ? null : el("button", { type: "button", className: "flat bare", ariaLabel: t("task.putOffOf", { title: x.title }), title: t("task.putOff"), onclick: () => putOff(off, x.id, ["edit", t("task.choose"), () => taskEdit(x)]) }, icon("snooze", 18));
    return el("li", { className: x.done ? "done" : "" }, box, x.kind ? icon(taskIcon(x), 18) : null,
      el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => taskEdit(x) }, x.title), x.important ? el("span", { className: "matters" }, icon("flag", 14), t("task.matters")) : null,
        about ? el("small", {}, about) : null, x.note ? el("small", {}, x.note) : null),
      x.due ? el("small", { className: !x.done && x.due < now ? "bad" : "" }, dueText(x, now)) : null, off);
  }));
}

/** One line to add a task: what, and by when. The rest is one click away. */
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
  return el("div", { className: "taskform" }, title, due, add, button(t("task.more"), () => taskEdit(null, { title: title.value, due: due.value, ...link }), { flat: true }));
}
