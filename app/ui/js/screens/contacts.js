// Contacts: a list you can search, and one page for each person.
import { blank, el, icon, button, confirm, dayName, face, fact, factLine, form, head, money, moneys, quiet, recordPage, say, subhead, today, when } from "../ui.js";
import { S, dealWord, fieldsOf, stageOf } from "../state.js";
import { done, go, refresh } from "../app.js";
import { look } from "../frame.js";
import { list } from "../list.js";
import { views, yesNo } from "../views.js";
import { companyFacts } from "./companies.js";
import { editDeal, fieldInput, fieldValues } from "./deals.js";
import { draftRow } from "./approvals.js";
import { duplicates, merge } from "./tidy.js";
import { taskForm, taskList } from "./today.js";
import { t, plural } from "../strings.js";

const shown = {};  // what the list was searched for and sorted by
const parts = typed => typed.split(",").map(x => x.trim()).filter(Boolean);

export function contactForm(c, company = "") {
  const fields = fieldsOf("contact");
  form({
    title: t(c ? "contact.edit" : "contact.add"), yes: t(c ? "page.save" : "contact.add"), note: c ? null : t("contact.addNote"),
    fields: [
      { key: "name", label: t("contact.name"), value: c?.name },
      { key: "email", label: t("contact.email"), type: "email", value: c?.email },
      { key: "phone", label: t("contact.phone"), type: "tel", value: c?.phone },
      { key: "company", label: t("contact.company"), value: company },
      { key: "role", label: t("contact.role"), value: c?.role, placeholder: t("contact.roleHint") },
      { key: "source", label: t("contact.source"), value: c?.source, placeholder: t("contact.sourceHint") },
      { key: "tags", label: t("contact.tags"), value: c?.tags.join(", "), hint: t("contact.tagsHint") },
      { key: "do_not_contact", label: t("contact.dnc"), type: "checkbox", value: c?.do_not_contact },
      ...fields.map(f => fieldInput(f, c?.fields[f.id])),
      // A new contact asks only for what is known at the first call.
      ...(c ? [
        { key: "more_emails", label: t("contact.moreEmails"), value: c.more_emails.join(", "), hint: t("contact.tagsHint") },
        { key: "more_phones", label: t("contact.morePhones"), value: c.more_phones.join(", "), hint: t("contact.tagsHint") },
        { key: "legal", label: t("contact.legal"), value: c.legal, hint: t("contact.legalHint"), options: ["", "individual", "company"].map(x => [x, t(`contact.legal.${x || "none"}`)]) },
        { key: "consent", label: t("consent.title"), value: c.consent.state ?? "", options: ["", "given", "refused"].map(x => [x, t(`consent.${x || "none"}`)]) },
        { key: "consent_source", label: t("consent.source"), value: c.consent.source, placeholder: t("consent.sourceHint") },
        { key: "consent_day", label: t("consent.day"), type: "date", value: c.consent.day },
      ] : []),
    ],
    save: async v => {
      const saved = await quiet("save_contact", { id: c?.id ?? null, input: {
        name: v.name, email: v.email, phone: v.phone, company: v.company, role: v.role, source: v.source, do_not_contact: v.do_not_contact,
        tags: parts(v.tags), fields: fieldValues(fields, v),
        ...(c ? { more_emails: parts(v.more_emails), more_phones: parts(v.more_phones), legal: v.legal, consent: { state: v.consent, source: v.consent_source, day: v.consent_day } } : {}),
      } });
      if (c) await done(); else { await refresh(); setTimeout(() => go("contacts", { id: saved.id })); }
    },
  });
}
export const addContact = () => contactForm(null);

const COLUMNS = () => [
  { key: "next_task", label: t("contact.next"), cell: c => c.next_task ? el("span", { className: c.next_due && c.next_due < today() ? "bad" : "" }, c.next_task) : "" },
  { key: "email", label: t("contact.email"), cell: c => c.email, minor: true }, { key: "phone", label: t("contact.phone"), cell: c => c.phone, minor: true },
  { key: "role", label: t("contact.role"), cell: c => c.role, minor: true }, { key: "tags", label: t("contact.tags"), cell: c => c.tags.join(", "), minor: true }, { key: "source", label: t("contact.source"), cell: c => c.source, minor: true },
  { key: "open_deals", label: t("contact.openDeals"), cell: c => String(c.open_deals || ""), num: true, minor: true }, { key: "last_touch", label: t("contact.lastTouch"), cell: c => when(c.last_touch), minor: true },
  { key: "created", label: t("contact.since"), cell: c => dayName(c.created.slice(0, 10)), minor: true }, { key: "updated", label: t("contact.changed"), sort: "updated", cell: c => when(c.updated), minor: true },
  ...fieldsOf("contact").map(f => ({ key: f.id, label: f.name, sort: f.id, num: f.kind === "number", minor: true, cell: c => fieldText(f, c.fields[f.id]) })),
];
const USUAL = ["next_task", "email", "phone", "open_deals", "updated"];
const FIELDS = () => [["name", "contact.name"], ["company", "contact.company"], ["place", "filter.place"], ["role", "contact.role"], ["email", "contact.email"], ["phone", "contact.phone"], ["source", "contact.source"], ["tags", "contact.tags", "tags"], ["last_touch", "contact.lastTouch", "day"],
  ["next_task", "contact.next"], ["next_due", "contact.nextDue", "day"], ["open_deals", "contact.openDeals", "number"], ["created", "contact.since", "day"], ["updated", "contact.changed", "day"],
  ["legal", "contact.legal", "choice", ["individual", "company"].map(x => [x, t(`contact.legal.${x}`)])], ["consent", "consent.title", "choice", ["given", "refused"].map(x => [x, t(`consent.${x}`)])], ["do_not_contact", "contact.dnc", "choice", yesNo()],
].map(([key, label, kind = "text", options]) => ({ key, label: t(label), kind, options }));
/** Views every business starts with. How long is "quiet" depends on its type. */
function starters() {
  const days = S.crm.templates.find(x => x.id === S.crm.business.template)?.quiet_days ?? 14;
  const look = (...rules) => ({ filter: { any: false, rules: rules.map(([field, op, value = ""]) => ({ field, op, value })) } });
  return [{ key: "quiet", name: t("views.quiet", { days }), look: look(["last_touch", "older", String(days)], ["do_not_contact", "is", "no"]) }, { key: "late", name: t("views.late"), look: look(["next_due", "older", "0"]) },
    { key: "unplanned", name: t("views.unplanned"), look: look(["next_task", "empty"]) }, { key: "new", name: t("views.new"), look: look(["created", "within", "7"]) }];
}

/** Change the ticked contacts together. What is left empty stays as it is. */
function changeMany(ids) {
  const fields = fieldsOf("contact");
  form({ title: plural("many.title", ids.length), yes: t("many.yes"), note: t("many.note"),
    fields: [{ key: "add", label: t("many.addTags"), hint: t("contact.tagsHint") }, { key: "remove", label: t("many.removeTags") }, { key: "source", label: t("contact.source"), placeholder: t("contact.sourceHint") }, { key: "company", label: t("contact.company") },
      { key: "dnc", label: t("contact.dnc"), options: [["", t("many.leave")], ...yesNo()] }, ...fields.map(f => fieldInput(f, ""))],
    save: async v => {
      const typed = Object.fromEntries(Object.entries(fieldValues(fields, v)).filter(x => x[1]));
      await quiet("update_contacts", { ids, input: { add_tags: parts(v.add), remove_tags: parts(v.remove), source: v.source || null, company: v.company || null, do_not_contact: v.dnc ? v.dnc === "yes" : null, fields: typed } });
      await done();
    } });
}

async function all(main) {
  const n = S.crm.summary.contacts;
  main.append(head(t("contact.title"), n ? plural("contact.count", n) : null, n > 1 ? button(t("same.find"), () => go("contacts", { same: true }), { ico: "merge" }) : "", button(t("contact.add"), addContact, { dark: true, ico: "add" })));
  if (!n) return main.append(blank("contacts", t("contact.none"), t("contact.noneText")));
  const cols = COLUMNS(), { tabs, tools } = await views({ on: "contact", state: shown, ready: starters(), cols, usual: USUAL, fields: FIELDS(), redraw: () => go("contacts", { focus: false }) });
  const { view, ready } = list({
    command: "crm_contacts", state: shown, title: t("contact.title"), hint: t("contact.search"), tools, open: c => go("contacts", { id: c.id }), peek: quickLook,
    bulk: [{ label: t("many.change"), ico: "edit", run: changeMany }, { label: t("many.merge"), ico: "merge", exactly: 2, run: merge }],
    cols: [{ label: t("contact.name"), sort: "name", cell: c => el("span", { className: "person" }, face(c.name), el("span", {}, c.name, el("small", {}, c.company))) }, ...cols.filter(c => (shown.columns?.length ? shown.columns : USUAL).includes(c.key))],
  });
  main.append(tabs, ...view);
  await ready;
}

const ICON = { call: "call", meeting: "meeting", note: "note", task: "task", draft: "email", move: "deals" };
/** Everything that happened with a contact or a deal, the newest first, a page at a time. */
export function timeline(command, id) {
  const box = el("div", {}), list = el("ul", { className: "rows" });
  const entry = m => el("li", {}, icon(ICON[m.kind], 18), el("div", { className: "grow" }, m.title ? el("strong", {}, m.title) : null,
    m.kind === "task" ? el("small", {}, m.detail === "done" ? t("time.done") : t("time.task")) : m.kind === "draft" ? el("small", {}, t(`draft.${m.detail}`)) : m.detail ? el("p", { className: "said" }, m.detail) : null,
    el("small", {}, [when(m.at), m.minutes ? plural("draft.min", m.minutes) : ""].filter(Boolean).join(", "))));
  const read = async after => {
    let page;
    try { page = await quiet(command, { id, after }); } catch (e) { return say(String(e), true); }
    list.append(...page.rows.map(entry));
    box.replaceChildren(list.children.length ? list : el("p", { className: "quiet" }, t("time.none")), page.next ? button(t("page.more"), () => read(page.next)) : "");
  };
  read(null);
  return box;
}

/** The time a person typed, with the offset this computer has on that day. */
function withOffset(local) {
  const min = -new Date(local).getTimezoneOffset(), two = v => String(Math.trunc(v)).padStart(2, "0");
  return `${local.slice(0, 16)}:00${min < 0 ? "-" : "+"}${two(Math.abs(min) / 60)}:${two(Math.abs(min) % 60)}`;
}

/** Write down a call or a meeting that took place. */
export function logActivity(c, deals, about = "") {
  const now = new Date(), two = v => String(v).padStart(2, "0");
  form({ title: t("time.logWith", { name: c.name }), yes: t("page.save"), note: t("time.logNote"),
    fields: [{ key: "kind", label: t("time.kind"), options: ["call", "meeting"].map(k => [k, t(`time.${k}`)]) }, { key: "title", label: t("time.about") },
      { key: "at", label: t("draft.when"), type: "datetime-local", value: `${today()}T${two(now.getHours())}:${two(now.getMinutes())}` }, { key: "minutes", label: t("draft.minutes"), type: "number" },
      ...(deals.length ? [{ key: "deal_id", label: dealWord(), value: about, options: [["", ""], ...deals.map(d => [d.id, d.title])] }] : []), { key: "text", label: t("time.text"), rows: 4 }],
    save: async v => {
      if (!v.at) throw t("time.needsTime");
      await quiet("add_activity", { input: { kind: v.kind, contact_id: c.id, deal_id: v.deal_id || null, title: v.title, text: v.text, at: withOffset(v.at), minutes: v.minutes ? Number(v.minutes) : null } });
      await refresh();
    } });
}

/** A box to write a note in, about a contact or one of their deals. */
export function noteForm(contactId, dealId = null) {
  const text = el("textarea", { rows: 2, placeholder: t("note.hint"), ariaLabel: t("note.hint"), maxLength: 4000 });
  return el("div", { className: "noteform" }, text, button(t("note.add"), async () => {
    if (!text.value.trim()) return text.focus();
    try { await quiet("add_note", { contactId, dealId, text: text.value }); await refresh(); } catch (e) { say(String(e), true); }
  }));
}

/** Write an email to this contact. It becomes a draft that waits for approval like any other. */
export function writeEmail(c, dealId = null) {
  form({ title: t("draft.writeTo", { name: c.name }), yes: t("draft.save"), note: t("draft.saveNote"),
    fields: [{ key: "subject", label: t("draft.subject") }, { key: "body", label: t("draft.body"), rows: 8 }, { key: "marketing", label: t("draft.marketing"), type: "checkbox" }],
    save: async v => { await quiet("draft_email", { contactId: c.id, dealId, ...v }); say(t("draft.saved")); await refresh(); } });
}

export const fieldText = (f, v) => !v ? "" : f.kind === "date" ? dayName(v) : f.kind === "yes_no" ? t(`field.${v}`) : v;
/** The details of a contact. On its own page each one can be changed in place. */
function details(c, company) {
  const set = (key, value, more = {}) => company === undefined ? null : { value, ...more, save: v => quiet("save_contact", { id: c.id, input: more.input ? more.input(v) : { [key]: v } }).then(() => done()) };
  return el("dl", { className: "facts" },
    fact("email", t("contact.email"), c.email, set("email", c.email, { type: "email" })), c.more_emails.length ? fact("email", t("contact.moreEmails"), c.more_emails.join(", ")) : "",
    fact("phone", t("contact.phone"), c.phone, set("phone", c.phone, { type: "tel" })), c.more_phones.length ? fact("phone", t("contact.morePhones"), c.more_phones.join(", ")) : "",
    company === undefined ? "" : fact("companies", t("contact.company"), company?.name, set("company", company?.name ?? "")),
    company === undefined && !c.role ? "" : fact("briefcase", t("contact.role"), c.role, set("role", c.role)),
    company === undefined && !c.source ? "" : fact("lead", t("contact.source"), c.source, set("source", c.source)),
    company === undefined && !c.tags.length ? "" : fact("tag", t("contact.tags"), c.tags.join(", "), set("tags", c.tags.join(", "), { input: v => ({ tags: parts(v) }) })),
    c.legal ? fact("person", t("contact.legal"), t(`contact.legal.${c.legal}`)) : "", c.consent.state ? fact("shield", t("consent.title"), [t(`consent.${c.consent.state}`), c.consent.source, dayName(c.consent.day)].filter(Boolean).join(", ")) : "",
    ...fieldsOf("contact").filter(f => company !== undefined || c.fields[f.id]).map(f => { const { type, options } = fieldInput(f, c.fields[f.id]); return fact("field", f.name, fieldText(f, c.fields[f.id]), set(f.id, c.fields[f.id] ?? "", { type, options, input: v => ({ fields: { [f.id]: v } }) })); }),
    fact("clock", t("contact.since"), dayName(c.created.slice(0, 10))));
}

/** One sentence on where things stand, and the few numbers under it. */
function summary({ contact: c, deals, tasks, drafts }) {
  const waiting = drafts.filter(d => d.state === "waiting").length, now = today(), value = {};
  const next = tasks.filter(x => !x.done).sort((a, b) => (a.due || "9").localeCompare(b.due || "9"))[0], open = deals.filter(d => stageOf(d)?.outcome === "open");
  for (const d of open) if (d.amount != null) value[d.currency] = (value[d.currency] ?? 0) + d.amount;
  const late = next?.due && next.due < now;
  const stands = c.do_not_contact ? ["alert", t("stands.dnc")] : waiting ? ["approvals", plural("stands.waiting", waiting)]
    : !next ? ["flag", t("stands.none")] : late ? ["clock", t("stands.late", { title: next.title, day: dayName(next.due) })] : ["task", next.due ? t("stands.next", { title: next.title, day: dayName(next.due) }) : t("stands.nextOpen", { title: next.title })];
  return { stands, facts: [[t("contact.openDeals"), moneys(value) || String(open.length || t("contact.noOpen"))], [t("contact.nextDue"), next?.due ? dayName(next.due) : next ? t("contact.noDay") : t("contact.noOpen"), late ? "bad" : ""],
    [t("consent.title"), t(`consent.${c.consent.state || "none"}`)]] };
}

async function quickLook({ id }) {
  let card;
  try { card = await quiet("contact_card", { id }); } catch (e) { return say(String(e), true); }
  const { stands, facts } = summary(card), c = card.contact;
  look(c.name, () => go("contacts", { id }), el("p", { className: "stands" }, icon(stands[0], 20), stands[1]), factLine(facts), el("h3", {}, t("contact.details")), details(c),
    el("h3", {}, t("today.tasks")), taskList(card.tasks, t("task.none"), true));
}

function one(main, card) {
  const { contact: c, company, deals, parts: also, tasks, drafts } = card;
  const remove = () => confirm({ title: t("contact.remove", { name: c.name }), text: t("contact.removeText"), note: t("contact.removeNote"), yes: t("contact.removeYes"), run: async () => {
    await quiet("delete_contact", { id: c.id });
    await done({ id: null });
  } });
  const top = subhead(t("contact.title"), () => go("contacts"), c.name, [c.role, company?.name].filter(Boolean).join(", "),
    button(t("contact.edit"), () => contactForm(c, company?.name), { ico: "edit" }), button(t("time.log"), () => logActivity(c, deals), { ico: "call" }), button(t("draft.write"), () => writeEmail(c), { dark: true, ico: "email", disabled: !c.email || c.do_not_contact }));
  top.querySelector(".head").prepend(face(c.name, true));
  main.append(...recordPage(top, {
    ...summary(card),
    details: [
      el("section", {}, el("h2", {}, t("contact.details")), details(c, company)),
      company ? el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("contact.company")), button(t("company.open"), () => go("companies", { id: company.id }), { flat: true })), companyFacts(company)) : "",
      el("p", { className: "danger" }, button(t("contact.removeYes"), remove, { flat: true, ico: "remove" }))],
    story: [el("section", {}, el("h2", {}, t("time.title")), noteForm(c.id), timeline("contact_timeline", c.id))],
    next: [
      el("section", {}, el("h2", {}, t("contact.nextStep")), taskForm({ contact_id: c.id }), taskList(tasks, t("task.none"), true)),
      drafts.length ? el("section", {}, el("h2", {}, t("nav.approvals")), el("ul", { className: "rows" }, ...drafts.map(d => draftRow({ ...d, contact: "" })))) : "",
      el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("deal.title")), button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null, c), { flat: true, ico: "add" })),
        deals.length ? el("ul", { className: "rows" }, ...deals.map(d => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("deals", { id: d.id }) }, d.title), el("small", {}, stageOf(d)?.name)), el("span", { className: "num" }, money(d.amount, d.currency)))))
          : el("p", { className: "quiet" }, t("deal.noneHere")),
        also.length ? el("div", {}, el("h3", {}, t("people.also")), el("ul", { className: "rows" }, ...also.map(p => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("deals", { id: p.deal_id }) }, p.deal), el("small", {}, p.role)))))) : "")],
  }));
}

export default {
  async render(main, { id, same } = {}) {
    if (same) return duplicates(main);
    // The contact may have been removed since this page was opened.
    const card = id && await quiet("contact_card", { id }).catch(() => null);
    return card ? one(main, card) : all(main);
  },
};
