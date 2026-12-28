// Deals: a board of steps, a list, a forecast by month, and one page for each deal.
import { $, blank, button, confirm, dayName, el, face, fact, factLine, form, head, icon, inplace, money, moneys, picker, quiet, recordPage, say, subhead, table, today, when } from "../ui.js";
import { S, dealWord, fieldsOf, keep, kept, stageOf } from "../state.js";
import { done, go, refresh } from "../app.js";
import { look, menu } from "../frame.js";
import { list } from "../list.js";
import { editColumns, views, yesNo } from "../views.js";
import { fieldText, logActivity, noteForm, timeline, writeEmail } from "./contacts.js";
import { draftRow } from "./approvals.js";
import { editSteps } from "./settings.js";
import { taskForm, taskList } from "../tasks.js";
import { t, plural } from "../strings.js";

let across = 0;   // how far the board was moved sideways
const shown = {}; // what the list was searched for and sorted by
/** The pipeline on the board and in the forecast. */
const pipeline = () => S.crm.business.pipelines.find(p => p.id === kept("pipe")) ?? S.crm.business.pipelines[0];
/** Steps to choose from, with the pipeline in front once there is more than one. */
const stepOptions = b => b.stages.map(s => [s.id, b.pipelines.length > 1 ? `${b.pipelines.find(p => p.id === s.pipeline)?.name}: ${s.name}` : s.name]);

const INPUT = { number: "text", date: "date", link: "url", text: "text" };
/** The form field for a custom field, and what was typed in all of them. */
export const fieldInput = (f, value) => ({ key: `field:${f.id}`, label: f.name, value: value ?? "", type: INPUT[f.kind],
  options: f.kind === "choice" ? [["", ""], ...new Set([...f.options, ...(value ? [value] : [])])].map(o => Array.isArray(o) ? o : [o, o]) : f.kind === "yes_no" ? [["", ""], ...yesNo()] : null });
export const fieldValues = (fields, typed) => Object.fromEntries(fields.map(f => [f.id, typed[`field:${f.id}`]]));

const save = (id, input) => quiet("save_deal", { id, input });
/** How long a deal has been in its step. */
export const days = d => Math.max(0, Math.floor((Date.now() - new Date(d.stage_since)) / 864e5));
const isOpen = d => stageOf(d)?.outcome === "open";
const stuck = d => { const limit = stageOf(d)?.stale_days; return isOpen(d) && limit && days(d) >= limit; };
const passed = d => isOpen(d) && d.closes && d.closes < today();

/** Move a deal to a step. A lost one asks why first. */
async function move(d, stage) {
  if (d.stage === stage) return;
  const to = async (input = {}) => {
    await save(d.id, { stage, ...input });
    await done();
    $(`[data-move="${d.id}"]`)?.focus();
  };
  if (stageOf({ stage }).outcome === "lost") return form({ title: t("deal.whyLost", { title: d.title }), yes: t("deal.markLost"), note: t("deal.whyNote"),
    fields: [{ key: "why", label: t("deal.reason"), options: ["", "price", "time", "other", "silent", "fit"].map(x => [x && t(`lost.${x}`), t(`lost.${x || "none"}`)]) }, { key: "more", label: t("deal.reasonMore") }],
    save: v => to({ lost_reason: [v.why, v.more.trim()].filter(Boolean).join(": ") }) });
  try { await to(); } catch (e) { say(String(e), true); await refresh(); }
}
/** Every step a deal can go to: those of its own pipeline, then the start of the others. */
function moveMenu(d, opener) {
  const b = S.crm.business, here = stageOf(d).pipeline;
  menu(opener, [...b.stages.filter(s => s.pipeline === here && s.id !== d.stage).map(s => [{ won: "trophy", lost: "close" }[s.outcome] ?? "right", s.name, () => move(d, s.id)]),
    ...b.pipelines.filter(p => p.id !== here).map(p => ["forward", t("deal.toPipeline", { name: p.name }), () => move(d, b.stages.find(s => s.pipeline === p.id && s.outcome === "open").id)])]);
}

/** Add a deal, or change one. */
export function editDeal(d, contact = null, stage = null) {
  const b = S.crm.business, fields = fieldsOf("deal");
  if (!S.crm.summary.contacts) { say(t("deal.contactFirst")); return go("contacts"); }
  const start = stage ?? b.stages.find(s => s.outcome === "open" && s.pipeline === pipeline().id)?.id;
  form({
    title: d ? d.title : t("deal.addOne", { deal: dealWord() }), yes: t(d ? "page.save" : "deal.add"),
    fields: [
      { key: "title", label: t("deal.name"), value: d?.title, placeholder: t("deal.nameHint") },
      { key: "contact_id", label: t("deal.contact"), pick: picker({ command: "crm_contacts", value: contact, note: c => c.company ?? "" }) },
      { key: "amount", label: t("deal.amount"), value: d?.amount == null ? "" : String(d.amount / 100), hint: t("deal.amountHint") },
      { key: "currency", label: t("business.currency"), value: d?.currency ?? b.currency, options: S.crm.currencies.map(c => [c, t(`currency.${c}`)]) },
      ...(d ? [] : [{ key: "stage", label: t("deal.stage"), value: start, options: stepOptions({ ...b, stages: b.stages.filter(s => s.outcome !== "lost") }) }]),
      { key: "closes", label: t("deal.closes"), type: "date", value: d?.closes },
      ...fields.map(f => fieldInput(f, d?.fields[f.id])),
    ],
    save: async v => {
      if (!v.contact_id) throw t("deal.needsContact");
      const { title, contact_id, amount, currency, closes, stage: step } = v;
      await save(d?.id ?? null, { title, contact_id, amount, currency, closes, ...(d ? {} : { stage: step }), fields: fieldValues(fields, v) });
      await done();
    },
  });
}

// ---------- the board

const next = d => !isOpen(d) ? null : d.next_task ? el("small", { className: d.next_due && d.next_due < today() ? "age bad" : "age" }, icon("task", 14), el("span", {}, d.next_task)) : el("small", { className: "age warn" }, icon("flag", 14), t("views.unplanned"));
/** What a card can show under its name. The person picks; the choice stays in this window. */
const PARTS = () => [
  { key: "amount", label: t("deal.amount"), show: d => el("div", { className: "num amount" }, money(d.amount, d.currency) || t("deal.noAmount")) },
  { key: "next", label: t("contact.nextStep"), show: next },
  { key: "closes", label: t("deal.closes"), show: d => d.closes ? el("small", { className: passed(d) ? "age bad" : "age" }, icon("calendar", 14), dayName(d.closes)) : null },
  { key: "company", label: t("contact.company"), show: d => d.company ? el("small", { className: "age" }, icon("companies", 14), el("span", {}, d.company)) : null },
  ...fieldsOf("deal").map(f => ({ key: f.id, label: f.name, show: d => d.fields[f.id] ? el("small", {}, `${f.name}: ${fieldText(f, d.fields[f.id])}`) : null })),
  { key: "contact", label: t("deal.contact"), foot: d => [face(d.contact), el("small", { className: "grow" }, d.contact)] },
  { key: "age", label: t("deal.age"), foot: d => stuck(d) ? el("small", { className: "age bad" }, icon("clock", 14), t("deal.stuck", { days: plural("deal.days", days(d)) })) : days(d) ? el("small", { className: "age" }, icon("clock", 14), plural("deal.days", days(d))) : null },
];
const onCard = () => (kept("card") ?? "amount,next,contact,age").split(",");

function card(d, parts) {
  const to = el("button", { type: "button", className: "flat bare", "data-move": d.id, "aria-haspopup": "menu", ariaLabel: t("deal.move", { title: d.title }), title: t("deal.moveShort"), onclick: () => moveMenu(d, to) }, icon("forward", 18));
  return el("li", { className: "dealcard", draggable: true, ondragstart: ev => { ev.dataTransfer.setData("text/plain", d.id); ev.dataTransfer.effectAllowed = "move"; } },
    el("button", { type: "button", className: "link rowname", onclick: () => go("deals", { id: d.id }) }, d.title),
    ...parts.filter(p => p.show).map(p => p.show(d)),
    el("div", { className: "dealfoot" }, ...parts.filter(p => p.foot).flatMap(p => p.foot(d)), el("span", { className: "push" }), to));
}

async function board(main) {
  const b = S.crm.business, columns = await quiet("crm_board", { pipeline: pipeline().id }), parts = PARTS().filter(p => onCard().includes(p.key)), wide = kept("ends") === "1";
  const fold = on => { keep("ends", on ? "" : "1"); refresh(); };
  const box = el("div", { className: "board", tabIndex: 0, role: "region", ariaLabel: t("deal.title"), onscroll: () => { across = box.scrollLeft; } }, ...columns.map(({ stage, count, value, deals: here }) => {
    const s = b.stages.find(x => x.id === stage), ended = s.outcome !== "open", ico = icon(s.outcome === "won" ? "trophy" : "close", 18);
    const col = ended && !wide ? el("section", { className: `col slim ${s.outcome}`, ariaLabel: s.name }, el("button", { type: "button", className: "flat", "aria-expanded": "false", onclick: () => fold(false) }, ico, el("span", {}, s.name), el("small", { className: "num" }, String(count))))
      : el("section", { className: `col ${s.outcome}`, ariaLabel: s.name },
        el("header", {}, el("h2", {}, s.name), el("span", { className: "quiet num" }, String(count)), ended ? el("button", { type: "button", className: "flat bare", ariaLabel: t("deal.fold", { name: s.name }), title: t("deal.foldShort"), onclick: () => fold(true) }, icon("minus", 16)) : null),
        el("small", {}, [moneys(value), !ended && s.chance != null ? t("deal.chanceOf", { n: s.chance }) : ""].filter(Boolean).join(", ") || " "),
        here.length ? el("ul", {}, ...here.map(d => card(d, parts)), count > here.length ? el("li", { className: "quiet small" }, t("deal.more", { n: count - here.length })) : null) : null,
        ended ? null : el("button", { type: "button", className: "flat addhere", ariaLabel: t("deal.addTo", { deal: dealWord(), name: s.name }), onclick: () => editDeal(null, null, s.id) }, icon("add", 16), t("deal.add")));
    col.ondragover = ev => { ev.preventDefault(); col.classList.add("over"); };
    col.ondragleave = ev => { if (!col.contains(ev.relatedTarget)) col.classList.remove("over"); };
    col.ondrop = ev => { ev.preventDefault(); col.classList.remove("over"); const d = columns.flatMap(c => c.deals).find(x => x.id === ev.dataTransfer.getData("text/plain")); if (d) move(d, s.id); };
    return col;
  }));
  main.append(box);
  box.scrollLeft = across;
}

// ---------- the list

const edited = (label, d, value, edit) => inplace(t("deal.fieldOf", { field: label, title: d.title }), value, { ...edit, save: v => save(d.id, edit.input(v)).then(() => done()) });
const COLUMNS = () => [
  { key: "stage", label: t("deal.stage"), cell: d => { const go = el("button", { type: "button", className: "inplace", "data-move": d.id, "aria-haspopup": "menu", ariaLabel: `${t("deal.move", { title: d.title })}, ${stageOf(d)?.name}`, onclick: () => moveMenu(d, go) }, el("span", {}, stageOf(d)?.name), icon("down", 14)); return go; } },
  { key: "amount", label: t("deal.amount"), sort: "amount", num: true, minor: true, cell: d => edited(t("deal.amount"), d, money(d.amount, d.currency), { value: d.amount == null ? "" : String(d.amount / 100), input: amount => ({ amount }) }) },
  { key: "closes", label: t("deal.closes"), sort: "closes", minor: true, cell: d => edited(t("deal.closes"), d, dayName(d.closes), { type: "date", value: d.closes, bad: passed(d), input: closes => ({ closes }) }) },
  { key: "next_task", label: t("contact.next"), cell: d => next(d) ?? "", minor: true },
  { key: "age", label: t("deal.age"), cell: d => el("span", { className: stuck(d) ? "bad" : "" }, plural("deal.days", days(d))), minor: true },
  ...(S.crm.business.pipelines.length > 1 ? [{ key: "pipeline", label: t("pipe.show"), minor: true, cell: d => S.crm.business.pipelines.find(p => p.id === stageOf(d)?.pipeline)?.name ?? "" }] : []),
  { key: "company", label: t("contact.company"), cell: d => d.company ?? "", minor: true }, { key: "lost_reason", label: t("deal.reason"), cell: d => d.lost_reason, minor: true },
  { key: "created", label: t("contact.since"), cell: d => dayName(d.created.slice(0, 10)), minor: true }, { key: "updated", label: t("contact.changed"), sort: "updated", cell: d => when(d.updated), minor: true },
  ...fieldsOf("deal").map(f => ({ key: f.id, label: f.name, sort: f.id, num: f.kind === "number", minor: true, cell: d => fieldText(f, d.fields[f.id]) })),
];
const USUAL = ["stage", "amount", "closes", "next_task", "age"];
const FIELDS = () => {
  const b = S.crm.business, choice = (key, label, options) => ({ key, label: t(label), kind: "choice", options });
  return [["title", "deal.name"], ["contact", "deal.contact"], ["company", "contact.company"], ["amount", "deal.amount", "number"], ["closes", "deal.closes", "day"], ["next_task", "contact.next"], ["next_due", "contact.nextDue", "day"], ["lost_reason", "deal.reason"],
    ["stage_since", "deal.since", "day"], ["created", "contact.since", "day"], ["updated", "contact.changed", "day"]].map(([key, label, kind = "text"]) => ({ key, label: t(label), kind }))
    .concat(choice("stage", "deal.stage", stepOptions(b)), choice("outcome", "deal.outcome", ["open", "won", "lost"].map(x => [x, t(`pipe.${x}`)])), choice("stuck", "deal.isStuck", yesNo()), choice("currency", "business.currency", S.crm.currencies.map(c => [c, t(`currency.${c}`)])),
      b.pipelines.length > 1 ? choice("pipeline", "pipe.show", b.pipelines.map(p => [p.id, p.name])) : []);
};
const rules = (...all) => ({ any: false, rules: all.map(([field, op, value = ""]) => ({ field, op, value })) });
const STARTERS = () => [["open", "views.open", []], ["soon", "views.soon", [["closes", "ahead", "30"]]], ["passed", "views.passed", [["closes", "older", "0"]]], ["stuck", "views.stuck", [["stuck", "is", "yes"]]], ["unplanned", "views.unplanned", [["next_task", "empty"]]]]
  .map(([key, name, more]) => ({ key, name: t(name), look: { filter: rules(["outcome", "is", "open"], ...more) } }));

async function rows(main) {
  const cols = COLUMNS(), { tabs, tools } = await views({ on: "deal", state: shown, ready: STARTERS(), cols, usual: USUAL, fields: FIELDS(), redraw: () => go("deals", { focus: false }) });
  const { view, ready } = list({ command: "crm_deals", state: shown, title: t("deal.title"), hint: t("deal.search"), tools, open: d => go("deals", { id: d.id }), peek: quickLook, name: d => d.title,
    cols: [{ label: dealWord(), sort: "title", cell: d => el("span", { className: "person" }, el("span", {}, d.title, el("small", {}, d.contact))) }, ...cols.filter(c => (shown.columns?.length ? shown.columns : USUAL).includes(c.key))] });
  main.append(tabs, ...view);
  await ready;
}

// ---------- the forecast

const monthName = m => new Date(`${m}-01T00:00`).toLocaleDateString([], { month: "long", year: "numeric" });
/** The list, with only the open deals of one month. */
function openMonth(month) {
  const [y, m] = month.split("-").map(Number), two = v => String(v).padStart(2, "0"), last = new Date(y, m - 1, 0);
  const span = month ? [["closes", "after", `${last.getFullYear()}-${two(last.getMonth() + 1)}-${two(last.getDate())}`], ["closes", "before", m === 12 ? `${y + 1}-01-01` : `${y}-${two(m + 1)}-01`]] : [["closes", "empty"]];
  Object.assign(shown, { search: "", view: "", sort: "closes", descending: false, filter: rules(["outcome", "is", "open"], ["pipeline", "is", pipeline().id], ...span) });
  keep("deals", "list");
  go("deals");
}
async function forecast(main) {
  const f = await quiet("crm_forecast", { pipeline: pipeline().id }), now = today().slice(0, 7), this_ = f.months.find(m => m.month === now), late = f.months.filter(m => m.month && m.month < now).reduce((n, m) => n + m.count, 0);
  const blind = S.crm.business.stages.filter(s => s.pipeline === pipeline().id && s.outcome === "open" && s.chance == null && S.crm.summary.stages[s.id]);
  if (!f.months.length && !f.won) return main.append(blank("forecast", t("cast.none"), t("cast.noneText")));
  main.append(factLine([[t("cast.won"), moneys(f.won_value) || String(f.won)], [t("cast.thisMonth"), moneys(this_?.likely) || "0"], [t("cast.late"), String(late), late ? "bad" : ""]]),
    blind.length ? el("p", { className: "stands" }, icon("alert", 20), el("span", {}, t("cast.blind", { names: blind.map(s => s.name).join(", ") }), " ", button(t("cast.set"), () => editSteps(pipeline()), { flat: true }))) : "",
    table([t("cast.month"), `#${t("deal.title")}`, `#${t("cast.value")}`, `#${t("cast.likely")}`], f.months.map(m => [
      el("div", {}, el("button", { type: "button", className: "link rowname", onclick: () => openMonth(m.month) }, m.month ? monthName(m.month) : t("cast.noDay")), m.month && m.month < now ? el("small", { className: "bad" }, ` ${t("cast.passed")}`) : ""),
      { num: m.count }, { num: moneys(m.value) }, { num: moneys(m.likely) }]), t("cast.title")),
    el("p", { className: "quiet small" }, t("cast.how")));
}

// ---------- one deal

/** One sentence on where it stands, and the few numbers under it. */
function summary({ deal: d, tasks }) {
  const s = stageOf(d), todo = tasks.filter(x => !x.done)[0], late = todo?.due && todo.due < today();
  const stands = s.outcome === "won" ? ["trophy", t("stands.won", { day: when(d.stage_since) })] : s.outcome === "lost" ? ["close", d.lost_reason ? t("stands.lostFor", { why: d.lost_reason }) : t("stands.lost")]
    : passed(d) ? ["calendar", t("stands.passed", { day: dayName(d.closes) })] : late ? ["clock", t("stands.late", { title: todo.title, day: dayName(todo.due) })] : stuck(d) ? ["clock", t("deal.stuck", { days: plural("deal.days", days(d)) })]
      : !todo ? ["flag", t("stands.none")] : ["task", todo.due ? t("stands.next", { title: todo.title, day: dayName(todo.due) }) : t("stands.nextOpen", { title: todo.title })];
  return { stands, facts: [[t("deal.amount"), money(d.amount, d.currency) || t("deal.noAmount")], [t("deal.stage"), s.name], ...(s.outcome === "open" ? [[t("deal.chance"), s.chance == null ? t("contact.missing") : `${s.chance}%`]] : []), [t("deal.closes"), dayName(d.closes) || t("cast.noDay"), passed(d) ? "bad" : ""]] };
}
function details({ deal: d, contact: c, company: k }) {
  const set = (value, input, more) => ({ value, ...more, save: v => save(d.id, input(v)).then(() => done()) }), link = (name, run) => el("button", { type: "button", className: "link", onclick: run }, name);
  return el("dl", { className: "facts" }, fact("money", t("deal.amount"), money(d.amount, d.currency), set(d.amount == null ? "" : String(d.amount / 100), amount => ({ amount }))),
    fact("calendar", t("deal.closes"), dayName(d.closes), set(d.closes, closes => ({ closes }), { type: "date" })),
    fact("person", t("deal.contact"), link(c.name, () => go("contacts", { id: c.id }))), k ? fact("companies", t("contact.company"), link(k.name, () => go("companies", { id: k.id }))) : "",
    stageOf(d).outcome === "lost" ? fact("flag", t("deal.reason"), d.lost_reason, set(d.lost_reason, lost_reason => ({ lost_reason }))) : "",
    ...fieldsOf("deal").map(f => { const { type, options } = fieldInput(f, d.fields[f.id]); return fact("field", f.name, fieldText(f, d.fields[f.id]), set(d.fields[f.id] ?? "", v => ({ fields: { [f.id]: v } }), { type, options })); }));
}
async function quickLook({ id }) {
  let one;
  try { one = await quiet("deal_card", { id }); } catch (e) { return say(String(e), true); }
  const { stands, facts } = summary(one);
  look(one.deal.title, () => go("deals", { id }), el("p", { className: "stands" }, icon(stands[0], 20), stands[1]), factLine(facts), el("h3", {}, t("contact.details")), details(one), el("h3", {}, t("today.tasks")), taskList(one.tasks, t("task.none"), true));
}

function people({ deal: d, contact: c, people: on }) {
  const person = (id, name, role, off) => el("li", {}, face(name), el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("contacts", { id }) }, name), el("small", {}, role)), off);
  const add = () => form({ title: t("people.add"), yes: t("people.add"), fields: [{ key: "contact", label: t("deal.contact"), pick: picker({ command: "crm_contacts", note: x => x.company ?? "" }) }, { key: "role", label: t("people.role"), placeholder: t("people.roleHint") }],
    save: async v => { if (!v.contact) throw t("deal.needsContact"); await quiet("link_person", { deal: d.id, contact: v.contact, role: v.role }); await done(); } });
  return el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("people.title")), button(t("people.add"), add, { flat: true, ico: "add" })), el("ul", { className: "rows" }, person(c.id, c.name, t("deal.contact")),
    ...on.map(p => person(p.contact_id, p.contact, p.role, button(t("people.off"), async () => { try { await quiet("unlink_person", { id: p.id }); await done(); } catch (e) { say(String(e), true); } }, { flat: true, title: t("people.offOf", { name: p.contact }) })))));
}

function one(main, all) {
  const { deal: d, contact: c, tasks, drafts } = all, b = S.crm.business, here = stageOf(d), steps = b.stages.filter(s => s.pipeline === here.pipeline), at = steps.indexOf(here);
  const remove = () => confirm({ title: t("deal.removeTitle", { title: d.title }), text: t("deal.removeText"), yes: t("deal.remove"), run: async () => { await quiet("delete_deal", { id: d.id }); await done({ id: null }); } });
  const others = button(t("pipe.moveDeal"), () => moveMenu(d, others), { flat: true, ico: "forward" });
  const top = subhead(t("deal.title"), () => go("deals"), d.title, [c.name, b.pipelines.length > 1 ? b.pipelines.find(p => p.id === here.pipeline).name : ""].filter(Boolean).join(", "),
    b.pipelines.length > 1 ? others : "", button(t("contact.edit"), () => editDeal(d, c), { ico: "edit" }), button(t("time.log"), () => logActivity(c, [d], d.id), { ico: "call" }), button(t("draft.write"), () => writeEmail(c, d.id), { dark: true, ico: "email", disabled: !c.email || c.do_not_contact }));
  top.append(el("div", { className: "stagebar", role: "group", ariaLabel: t("deal.stage") }, ...steps.map((s, i) => el("button", { type: "button", className: `${s.outcome} ${i < at && here.outcome === "open" ? "past" : ""}`, ariaCurrent: s === here ? "step" : null, "data-move": s === here ? d.id : null, onclick: () => move(d, s.id) }, s.name))));
  main.append(...recordPage(top, { ...summary(all),
    details: [el("section", {}, el("h2", {}, t("contact.details")), details(all)), el("p", { className: "danger" }, button(t("deal.remove"), remove, { flat: true, ico: "remove" }))],
    story: [el("section", {}, el("h2", {}, t("time.title")), noteForm(c.id, d.id), timeline("deal_timeline", d.id))],
    next: [el("section", {}, el("h2", {}, t("contact.nextStep")), taskForm({ deal_id: d.id }), taskList(tasks, t("task.none"), true)),
      drafts.length ? el("section", {}, el("h2", {}, t("nav.approvals")), el("ul", { className: "rows" }, ...drafts.map(x => draftRow({ ...x, contact: "" })))) : "", people(all)] }));
  const bar = $(".stagebar", main), step = $("[aria-current=step]", bar);
  bar.scrollLeft = step.offsetLeft - bar.offsetLeft - (bar.clientWidth - step.offsetWidth) / 2;  // in view on a narrow window
}

const VIEWS = { board: ["deals", board], list: ["list", rows], forecast: ["forecast", forecast] };
export default {
  async render(main, { id } = {}) {
    const found = id && await quiet("deal_card", { id }).catch(() => null);
    if (found) return one(main, found);
    const b = S.crm.business, as = VIEWS[kept("deals")] ? kept("deals") : "board", open = moneys(S.crm.summary.open_value);
    main.append(head(t("deal.title"), open ? t("deal.openValue", { value: open }) : null, button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null), { dark: true, ico: "add" })));
    const parts = PARTS();
    main.append(el("div", { className: "toolbar dealbar" }, el("div", { className: "seg", role: "group", ariaLabel: t("deal.view") }, ...Object.entries(VIEWS).map(([key, [ico]]) => el("button", { type: "button", "aria-pressed": String(key === as), onclick: () => { keep("deals", key); go("deals", { focus: false }); } }, icon(ico, 18), t(`deal.as.${key}`)))),
      b.pipelines.length > 1 && as !== "list" ? el("select", { ariaLabel: t("pipe.show"), onchange: ev => { keep("pipe", ev.target.value); across = 0; ev.target.blur(); refresh(); } }, ...b.pipelines.map(p => el("option", { value: p.id, selected: p === pipeline() }, p.name))) : "",
      as === "board" ? button(t("deal.cards"), () => editColumns(parts, onCard(), keys => { keep("card", keys.join()); return refresh(); }, t("deal.cardsTitle")), { ico: "settings" }) : ""));
    await VIEWS[as][1](main);
  },
};
