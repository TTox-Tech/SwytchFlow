// The calendar: tasks, calls, meetings and invitations of a day, a week or a month. Tasks and
// logged meetings can be dragged to another time; a click does the same from the keyboard.
import { $, addDays, button, el, form, head, icon, isoDay, picker, quiet, say, today, two, withOffset } from "../ui.js";
import { keep, kept } from "../state.js";
import { done, go, place, refresh } from "../app.js";
import { menu } from "../frame.js";
import { taskEdit, taskIcon } from "../tasks.js";
import { t, plural } from "../strings.js";

const VIEWS = ["day", "week", "month"];
let day = null, scrolled = null, held = null;  // the chosen day, how far the hours were scrolled, what is being dragged

// Seven columns do not fit on a phone: a week is then a day with the other six above it.
const phone = matchMedia("(max-width: 760px)");
phone.addEventListener("change", () => { if (place() === "calendar") go("calendar", { focus: false }); });
const view = () => { const v = kept("calendar") ?? "week"; return !VIEWS.includes(v) || (phone.matches && v === "week") ? "day" : v; };

const FIRST = (new Intl.Locale(navigator.language).getWeekInfo?.().firstDay ?? 1) % 7;
const at = iso => new Date(`${iso}T12:00`);  // noon exists on every day, also when the clocks change
const weekOf = iso => addDays(iso, -((at(iso).getDay() - FIRST + 7) % 7));
const days = (from, n) => Array.from({ length: n }, (_, i) => addDays(from, i));
const show = (iso, how) => at(iso).toLocaleDateString([], how);
const minutes = time => Number(time.slice(0, 2)) * 60 + Number(time.slice(3));
const clock = m => `${two(Math.floor(m / 60))}:${two(m % 60)}`;

const PLAN = { call: "call", meeting: "meeting", invite: "send" };
/** Both kinds of entry in one form. `move` is missing where the time is not ours to change. */
const fromTask = x => ({ id: x.id, day: x.due, time: x.time, title: x.title, who: x.contact, ico: taskIcon(x), done: x.done, long: 30, open: () => taskEdit(x),
  move: x.done ? null : (due, time) => quiet("change_task", { id: x.id, change: { due, time } }) });
function fromPlan(p) {
  const when = new Date(p.at), here = { day: isoDay(when), time: `${two(when.getHours())}:${two(when.getMinutes())}` };
  const invite = p.kind === "invite", move = invite ? null : (to, time) => quiet("move_activity", { id: p.id, at: withOffset(`${to}T${time || here.time}`) });
  return { ...here, id: p.id, title: p.title, who: p.contact, ico: PLAN[p.kind], long: p.minutes || 30, state: p.state, move,
    open: () => invite ? go("approvals", { id: p.id }) : form({ title: p.title, yes: t("page.save"), note: p.contact, fields: [{ key: "at", label: t("draft.when"), type: "datetime-local", value: `${here.day}T${here.time}` }],
      extra: [button(t("cal.contact"), () => { $("#dialog").close(); go("contacts", { id: p.contact_id }); }, { flat: true })],
      save: async v => { if (!v.at) throw t("time.needsTime"); await move(v.at.slice(0, 10), v.at.slice(11, 16)); await done(); } }) };
}

/** An invitation for this moment. It waits under Approvals like any other. */
function invite(on, time, list) {
  const from = minutes(time), also = list.filter(x => x.day === on && x.time && !x.done && minutes(x.time) < from + 30 && from < minutes(x.time) + x.long);
  form({ title: t("cal.inviteTitle"), yes: t("draft.save"), note: also.length ? t("cal.busy", { time, what: also.map(x => x.title).join(", ") }) : t("draft.saveNote"),
    fields: [{ key: "contact", label: t("deal.contact"), pick: picker({ command: "crm_contacts", note: c => c.company ?? "" }) }, { key: "title", label: t("cal.about") },
      { key: "at", label: t("draft.when"), type: "datetime-local", value: `${on}T${time}` }, { key: "minutes", label: t("draft.minutes"), type: "number", value: 30 }],
    save: async v => {
      if (!v.contact) throw t("deal.needsContact");
      if (!v.at) throw t("time.needsTime");
      await quiet("draft_meeting", { contactId: v.contact, dealId: null, title: v.title, starts: withOffset(v.at), minutes: Number(v.minutes) });
      say(t("draft.saved"));
      await refresh();
    } });
}
const choose = (opener, on, time, list) => menu(opener, [["task", t("cal.addTask"), () => taskEdit(null, { due: on, time })], ["meeting", t("cal.invite"), () => invite(on, time || "10:00", list)]]);

async function drop(on, time) {
  const x = held;
  held = null;
  if (!x || (x.day === on && x.time === time)) return;
  try { await x.move(on, time); await done(); } catch (e) { say(String(e), true); }
}
/** Something can be dropped here. `time` works out the time from the place, or keeps it. */
const target = (box, on, time) => Object.assign(box, { ondragover: ev => { if (held) ev.preventDefault(); }, ondrop: ev => { ev.preventDefault(); drop(on, time(ev)); } });

function entry(x) {
  const said = [x.time, x.title, x.who, x.state ? t(`draft.${x.state}`) : x.done ? t("time.done") : ""].filter(Boolean).join(", ");
  return el("button", { type: "button", className: ["ev", x.done ? "over" : "", x.state === "waiting" || x.state === "expired" ? "asks" : ""].join(" "), draggable: !!x.move, ariaLabel: said, title: said, onclick: x.open,
    ondragstart: ev => { held = { ...x, grab: ev.offsetY }; ev.dataTransfer.setData("text/plain", ""); }, ondragend: () => { held = null; } }, icon(x.ico, 14), el("span", {}, x.time ? el("small", {}, x.time) : null, " ", x.title));
}

/** Entries at the same time stand side by side. */
function lanes(list) {
  let group = [], ends = [], until = -1;
  const out = [], close = () => { for (const g of group) g.of = ends.length; out.push(...group); group = []; ends = []; };
  for (const x of [...list].sort((a, b) => a.time.localeCompare(b.time) || b.long - a.long)) {
    const from = minutes(x.time), to = Math.min(1440, from + Math.max(30, x.long));
    if (from >= until) close();
    let lane = ends.findIndex(e => e <= from);
    if (lane < 0) lane = ends.length;
    ends[lane] = to;
    until = Math.max(until, to);
    group.push({ x, from, to, lane });
  }
  close();
  return out;
}

/** The hours of one or more days, with what has no time on top. */
function hours(dates, list) {
  const now = new Date(), hour = 48, grid = el("div", { className: "cal", role: "region", ariaLabel: t("nav.calendar"), tabIndex: 0 });
  grid.style.setProperty("--n", dates.length);
  const column = on => {
    const col = el("div", { className: on === today() ? "daycol now" : "daycol", onclick: ev => {
      if (ev.target !== col) return;
      const time = clock(Math.min(47, Math.floor(ev.offsetY / hour * 2)) * 30), mark = el("span", { className: "slot" }, time);
      mark.style.top = `${minutes(time) / 60 * hour}px`;
      col.append(mark);
      choose(mark, on, time, list).addEventListener("toggle", e => { if (e.newState === "closed") mark.remove(); });
    } });
    for (const { x, from, to, lane, of } of lanes(list.filter(x => x.day === on && x.time))) {
      const b = entry(x);
      Object.assign(b.style, { top: `${from / 60 * hour}px`, height: `${(to - from) / 60 * hour - 2}px`, left: `${lane / of * 100}%`, width: `calc(${100 / of}% - 3px)` });
      col.append(b);
    }
    if (on === today()) { const line = el("span", { className: "nowline", ariaHidden: "true" }); line.style.top = `${(now.getHours() + now.getMinutes() / 60) * hour}px`; col.append(line); }
    // To the nearest quarter of an hour, counted from the top of what is dragged.
    return target(col, on, ev => clock(Math.max(0, Math.min(1425, Math.round((ev.clientY - col.getBoundingClientRect().top - held.grab) / hour * 4) * 15))));
  };
  grid.append(el("div", { className: "calfix" },
    el("div", { className: "caltop" }, el("span", {}), ...(dates.length > 1 ? dates.map(on => dayButton(on)) : [])),
    el("div", { className: "anytime" }, el("small", {}, t("cal.anyTime")), ...dates.map(on => target(el("div", {}, ...list.filter(x => x.day === on && !x.time).map(entry)), on, () => "")))),
    el("div", { className: "calhours" }, el("div", { className: "clockcol", ariaHidden: "true" }, ...Array.from({ length: 23 }, (_, h) => el("small", {}, `${two(h + 1)}:00`))), ...dates.map(column)));
  grid.onscroll = () => { scrolled = [dates[0], grid.scrollTop]; };
  // It opens at the first entry, or an hour ago if that is earlier.
  const first = Math.min(dates.includes(today()) ? now.getHours() * 60 : 540, ...list.filter(x => x.time && dates.includes(x.day)).map(x => minutes(x.time)));
  requestAnimationFrame(() => { grid.scrollTop = scrolled?.[0] === dates[0] ? scrolled[1] : Math.max(0, first / 60 - 1) * hour; });
  return grid;
}

const open = (on, as = view()) => { day = on; keep("calendar", as); go("calendar", { focus: false }); };
const dayButton = (on, n = 0) => el("button", { type: "button", className: on === today() ? "flat dayname now" : "flat dayname", ariaCurrent: on === day && view() === "day" ? "date" : null, ariaLabel: [show(on, { weekday: "long", day: "numeric", month: "long" }), n ? plural("cal.things", n) : ""].filter(Boolean).join(", "), onclick: () => open(on, "day") },
  el("small", {}, show(on, { weekday: "short" })), el("span", {}, String(at(on).getDate())));

function month(dates, list) {
  const own = day.slice(0, 7);
  return el("div", { className: "month" }, ...dates.map(on => {
    const here = list.filter(x => x.day === on).sort((a, b) => (a.time || "0").localeCompare(b.time || "0")), rest = here.length - 3;
    return target(el("div", { className: on.startsWith(own) ? "" : "other" }, dayButton(on, here.length), here.length ? el("span", { className: "many", ariaHidden: "true" }, String(here.length)) : null, ...here.slice(0, 3).map(entry),
      rest > 0 ? button(t("cal.rest", { n: rest }), () => open(on, "day"), { flat: true }) : null), on, () => held.time);
  }));
}

export default {
  async render(main, opts = {}) {
    if (opts.day) { day = opts.day; keep("calendar", "day"); delete opts.day; }
    day ??= today();
    const as = view(), week = days(weekOf(day), 7), first = weekOf(`${day.slice(0, 8)}01`);
    const last = isoDay(new Date(at(day).getFullYear(), at(day).getMonth() + 1, 0, 12));
    const dates = as === "day" ? [day] : as === "week" ? week : days(first, addDays(first, 35) > last ? 35 : 42);
    const got = await quiet("crm_agenda", { from: dates[0], to: dates.at(-1) });
    const list = [...got.tasks.map(fromTask), ...got.plans.map(fromPlan)];
    const step = n => {
      if (as !== "month") return open(addDays(day, n * (as === "week" ? 7 : 1)));
      open(isoDay(new Date(at(day).getFullYear(), at(day).getMonth() + n, 1, 12)));
    };
    const arrow = (ico, label, n) => el("button", { type: "button", className: "bare", ariaLabel: label, title: label, onclick: () => step(n) }, icon(ico, 18));
    const name = as === "day" ? show(day, { weekday: "long", day: "numeric", month: "long" }) : as === "month" ? show(day, { month: "long", year: "numeric" })
      : new Intl.DateTimeFormat([], { day: "numeric", month: "short", year: "numeric" }).formatRange(at(week[0]), at(week[6]));
    const add = button(t("shell.add"), () => choose(add, day, "", list), { dark: true, ico: "add" });
    main.append(head(t("nav.calendar"), name, add),
      el("div", { className: "toolbar calbar" }, arrow("back", t(`cal.before.${as}`), -1), button(t("today.title"), () => open(today())), arrow("right", t(`cal.after.${as}`), 1), el("span", { className: "grow" }),
        el("div", { className: "seg", role: "group", ariaLabel: t("cal.view") }, ...VIEWS.filter(v => v !== "week" || !phone.matches).map(v => el("button", { type: "button", "aria-pressed": String(v === as), onclick: () => open(day, v) }, t(`cal.${v}`))))),
      as === "day" ? el("div", { className: "strip" }, ...week.map(on => dayButton(on))) : "",
      got.cut ? el("p", { className: "small warn" }, t("cal.cut")) : "",
      as === "month" ? month(dates, list) : hours(dates, list));
  },
};
