// Contacts: a list you can search, and one page for each person.
import { blank, el, icon, button, confirm, dayName, face, factLine, form, head, money, moneys, quiet, recordPage, say, subhead, today, when } from "../ui.js";
import { S, dealWord, fieldsOf, stageOf } from "../state.js";
import { go, refresh } from "../app.js";
import { look } from "../frame.js";
import { list } from "../list.js";
import { editDeal, fieldInput, fieldValues } from "./deals.js";
import { draftRow } from "./approvals.js";
import { taskForm, taskList } from "./today.js";
import { t, plural } from "../strings.js";

const shown = {};  // what the list was searched for and sorted by
const parts = typed => typed.split(",").map(x => x.trim()).filter(Boolean);

function contactForm(c, company = "") {
  const fields = fieldsOf("contact");
  form({
    title: t(c ? "contact.edit" : "contact.add"), yes: t(c ? "page.save" : "contact.add"), note: c ? null : t("contact.addNote"),
    fields: [
      { key: "name", label: t("contact.name"), value: c?.name },
      { key: "email", label: t("contact.email"), type: "email", value: c?.email },
      { key: "phone", label: t("contact.phone"), type: "tel", value: c?.phone },
      { key: "company", label: t("contact.company"), value: company },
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
        name: v.name, email: v.email, phone: v.phone, company: v.company, source: v.source, do_not_contact: v.do_not_contact,
        tags: parts(v.tags), fields: fieldValues(fields, v),
        ...(c ? { more_emails: parts(v.more_emails), more_phones: parts(v.more_phones), legal: v.legal, consent: { state: v.consent, source: v.consent_source, day: v.consent_day } } : {}),
      } });
      if (c) await refresh(); else { await refresh(); setTimeout(() => go("contacts", { id: saved.id })); }
    },
  });
}
export const addContact = () => contactForm(null);

async function all(main) {
  const n = S.crm.summary.contacts, now = today();
  main.append(head(t("contact.title"), n ? plural("contact.count", n) : null, button(t("contact.add"), addContact, { dark: true, ico: "add" })));
  if (!n) return main.append(blank("contacts", t("contact.none"), t("contact.noneText")));
  const { view, ready } = list({
    command: "crm_contacts", state: shown, title: t("contact.title"), hint: t("contact.search"), open: c => go("contacts", { id: c.id }), peek: quickLook,
    cols: [
      { label: t("contact.name"), sort: "name", cell: c => el("span", { className: "person" }, face(c.name), el("span", {}, c.name, el("small", {}, c.company))) },
      { label: t("contact.next"), cell: c => c.next_task ? el("span", { className: c.next_due && c.next_due < now ? "bad" : "" }, c.next_task) : "" },
      { label: t("contact.email"), cell: c => c.email, minor: true },
      { label: t("contact.phone"), cell: c => c.phone, minor: true },
      { label: t("contact.openDeals"), cell: c => String(c.open_deals || ""), num: true, minor: true },
      { label: t("contact.changed"), sort: "updated", cell: c => when(c.updated), minor: true },
    ],
  });
  main.append(...view);
  await ready;
}

function companyForm(k) {
  form({ title: k.name, yes: t("page.save"),
    fields: [{ key: "name", label: t("contact.name"), value: k.name }, { key: "domain", label: t("company.domain"), value: k.domain, placeholder: "example.com" }, { key: "phone", label: t("contact.phone"), type: "tel", value: k.phone },
      { key: "address", label: t("company.address"), value: k.address, rows: 3 }, { key: "country", label: t("company.country"), value: k.country, hint: t("company.countryHint") }, { key: "tax_id", label: t("company.tax"), value: k.tax_id, hint: t("company.taxHint") }],
    save: async input => { await quiet("save_company", { id: k.id, input }); await refresh(); } });
}

const ICON = { call: "call", meeting: "meeting", note: "note", task: "task", draft: "email", move: "deals" };
/** Everything that happened with a contact, the newest first, a page at a time. */
function timeline(id) {
  const box = el("div", {}), list = el("ul", { className: "rows" });
  const entry = m => el("li", {}, icon(ICON[m.kind], 18), el("div", { className: "grow" }, m.title ? el("strong", {}, m.title) : null,
    m.kind === "task" ? el("small", {}, m.detail === "done" ? t("time.done") : t("time.task")) : m.kind === "draft" ? el("small", {}, t(`draft.${m.detail}`)) : m.detail ? el("p", { className: "said" }, m.detail) : null,
    el("small", {}, [when(m.at), m.minutes ? plural("draft.min", m.minutes) : ""].filter(Boolean).join(", "))));
  const read = async after => {
    let page;
    try { page = await quiet("contact_timeline", { id, after }); } catch (e) { return say(String(e), true); }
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
function logActivity(c, deals) {
  const now = new Date(), two = v => String(v).padStart(2, "0");
  form({ title: t("time.logWith", { name: c.name }), yes: t("page.save"), note: t("time.logNote"),
    fields: [{ key: "kind", label: t("time.kind"), options: ["call", "meeting"].map(k => [k, t(`time.${k}`)]) }, { key: "title", label: t("time.about") },
      { key: "at", label: t("draft.when"), type: "datetime-local", value: `${today()}T${two(now.getHours())}:${two(now.getMinutes())}` }, { key: "minutes", label: t("draft.minutes"), type: "number" },
      ...(deals.length ? [{ key: "deal_id", label: dealWord(), options: [["", ""], ...deals.map(d => [d.id, d.title])] }] : []), { key: "text", label: t("time.text"), rows: 4 }],
    save: async v => {
      if (!v.at) throw t("time.needsTime");
      await quiet("add_activity", { input: { kind: v.kind, contact_id: c.id, deal_id: v.deal_id || null, title: v.title, text: v.text, at: withOffset(v.at), minutes: v.minutes ? Number(v.minutes) : null } });
      await refresh();
    } });
}

/** Write an email to this contact. It becomes a draft that waits for approval like any other. */
function writeEmail(c) {
  form({ title: t("draft.writeTo", { name: c.name }), yes: t("draft.save"), note: t("draft.saveNote"),
    fields: [{ key: "subject", label: t("draft.subject") }, { key: "body", label: t("draft.body"), rows: 8 }, { key: "marketing", label: t("draft.marketing"), type: "checkbox" }],
    save: async v => { await quiet("draft_email", { contactId: c.id, dealId: null, ...v }); say(t("draft.saved")); await refresh(); } });
}

const fact = (name, label, value) => el("div", {}, el("dt", {}, icon(name, 18), label), el("dd", { className: value ? "" : "quiet" }, value || t("contact.missing")));
const details = c => el("dl", { className: "facts" },
  fact("email", t("contact.email"), [c.email, ...c.more_emails].filter(Boolean).join(", ")), fact("phone", t("contact.phone"), [c.phone, ...c.more_phones].filter(Boolean).join(", ")),
  c.legal ? fact("person", t("contact.legal"), t(`contact.legal.${c.legal}`)) : "", c.consent.state ? fact("shield", t("consent.title"), [t(`consent.${c.consent.state}`), c.consent.source, dayName(c.consent.day)].filter(Boolean).join(", ")) : "",
  c.source ? fact("lead", t("contact.source"), c.source) : "", c.tags.length ? fact("tag", t("contact.tags"), c.tags.join(", ")) : "",
  ...fieldsOf("contact").filter(f => c.fields[f.id]).map(f => fact("field", f.name, f.kind === "date" ? dayName(c.fields[f.id]) : f.kind === "yes_no" ? t(`field.${c.fields[f.id]}`) : c.fields[f.id])), fact("clock", t("contact.since"), dayName(c.created.slice(0, 10))));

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
  const { contact: c, company, deals, tasks, drafts } = card;
  const remove = () => confirm({ title: t("contact.remove", { name: c.name }), text: t("contact.removeText"), note: t("contact.removeNote"), yes: t("contact.removeYes"), run: async () => {
    await quiet("delete_contact", { id: c.id });
    await refresh({ id: null });
  } });
  const top = subhead(t("contact.title"), () => go("contacts"), c.name, company?.name,
    button(t("contact.edit"), () => contactForm(c, company?.name), { ico: "edit" }), button(t("time.log"), () => logActivity(c, deals), { ico: "call" }), button(t("draft.write"), () => writeEmail(c), { dark: true, ico: "email", disabled: !c.email || c.do_not_contact }));
  top.querySelector(".head").prepend(face(c.name, true));
  const text = el("textarea", { rows: 2, placeholder: t("note.hint"), ariaLabel: t("note.hint"), maxLength: 4000 });
  const addNote = button(t("note.add"), async () => {
    if (!text.value.trim()) return text.focus();
    try { await quiet("add_note", { contactId: c.id, dealId: null, text: text.value }); await refresh(); } catch (e) { say(String(e), true); }
  });
  main.append(...recordPage(top, {
    ...summary(card),
    details: [
      el("section", {}, el("h2", {}, t("contact.details")), details(c)),
      company ? el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("contact.company")), button(t("contact.edit"), () => companyForm(company), { flat: true, ico: "edit" })), el("dl", { className: "facts" },
        ...[["company", "contact.name", company.name], ["phone", "contact.phone", company.phone], ["globe", "company.domain", company.domain], ["pin", "company.address", company.address], ["flag", "company.country", company.country], ["invoice", "company.tax", company.tax_id]].filter(x => x[2]).map(([ico, label, value]) => fact(ico, t(label), value)))) : "",
      el("p", { className: "danger" }, button(t("contact.removeYes"), remove, { flat: true, ico: "remove" }))],
    story: [el("section", {}, el("h2", {}, t("time.title")), el("div", { className: "noteform" }, text, addNote), timeline(c.id))],
    next: [
      el("section", {}, el("h2", {}, t("contact.nextStep")), taskForm({ contact_id: c.id }), taskList(tasks, t("task.none"), true)),
      drafts.length ? el("section", {}, el("h2", {}, t("nav.approvals")), el("ul", { className: "rows" }, ...drafts.map(d => draftRow({ ...d, contact: "" })))) : "",
      el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("deal.title")), button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null, c), { flat: true, ico: "add" })),
        deals.length ? el("ul", { className: "rows" }, ...deals.map(d => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => editDeal(d, c) }, d.title), el("small", {}, stageOf(d)?.name)), el("span", { className: "num" }, money(d.amount, d.currency)))))
          : el("p", { className: "quiet" }, t("deal.noneHere")))],
  }));
}

export default {
  async render(main, { id } = {}) {
    // The contact may have been removed since this page was opened.
    const card = id && await quiet("contact_card", { id }).catch(() => null);
    return card ? one(main, card) : all(main);
  },
};
