// Contacts: a list you can search, and one page for each person.
import { el, icon, button, chip, confirm, dayName, face, form, head, money, quiet, say, subhead, table, today, when } from "../ui.js";
import { S, dealWord, fieldsOf, stageOf } from "../state.js";
import { go, refresh } from "../app.js";
import { editDeal, fieldInput, fieldValues } from "./deals.js";
import { draftRow } from "./approvals.js";
import { taskForm, taskList } from "./today.js";
import { t, plural } from "../strings.js";

let query = "";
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

async function list(main) {
  const all = S.crm.summary.contacts;
  main.append(head(t("contact.title"), all ? plural("contact.count", all) : null, button(t("contact.add"), addContact, { primary: true, ico: "add" })));
  if (!all) { main.append(el("div", { className: "start" }, icon("contacts", 32), el("h2", {}, t("contact.none")), el("p", { className: "quiet" }, t("contact.noneText")))); return; }
  const search = el("input", { type: "search", value: query, placeholder: t("contact.search"), ariaLabel: t("contact.search") });
  const box = el("div", {}), now = today();
  let rows = [], asked = 0, wait;
  const line = c => [el("div", { className: "person" }, face(c.name), el("div", {}, el("button", { type: "button", className: "link rowname", onclick: () => go("contacts", { id: c.id }) }, c.name), el("small", {}, c.company))), c.email, c.phone,
    c.next_task ? el("span", { className: c.next_due && c.next_due < now ? "bad" : "" }, c.next_task) : "", { num: c.open_deals || "" }];
  const read = async after => {
    const mine = ++asked;
    let page;
    try { page = await quiet("crm_contacts", { query: { search: query, after: after ?? null } }); } catch (e) { return say(String(e), true); }
    if (mine !== asked) return;  // something else was typed since
    rows = after ? [...rows, ...page.rows] : page.rows;
    box.replaceChildren(rows.length ? table([t("contact.name"), t("contact.email"), t("contact.phone"), t("contact.next"), `#${t("contact.openDeals")}`], rows.map(line), t("contact.title")) : el("p", { className: "quiet" }, t("contact.noMatch")),
      page.next ? button(t("page.more"), () => read(page.next)) : "");
  };
  search.oninput = () => { query = search.value; clearTimeout(wait); wait = setTimeout(read, 120); };
  main.append(el("div", { className: "toolbar" }, el("span", { className: "find" }, icon("search", 18), search)), box);
  await read();
}

function companyForm(k) {
  form({ title: k.name, yes: t("page.save"),
    fields: [{ key: "name", label: t("contact.name"), value: k.name }, { key: "domain", label: t("company.domain"), value: k.domain, placeholder: "example.com" }, { key: "phone", label: t("contact.phone"), type: "tel", value: k.phone },
      { key: "address", label: t("company.address"), value: k.address, rows: 3 }, { key: "country", label: t("company.country"), value: k.country, hint: t("company.countryHint") }, { key: "tax_id", label: t("company.tax"), value: k.tax_id, hint: t("company.taxHint") }],
    save: async input => { await quiet("save_company", { id: k.id, input }); await refresh(); } });
}

const ICON = { call: "phone", meeting: "meeting", note: "note", task: "approvals", draft: "email", move: "deals" };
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

function one(main, { contact: c, company, deals, tasks, drafts }) {
  const remove = () => confirm({ title: t("contact.remove", { name: c.name }), text: t("contact.removeText"), note: t("contact.removeNote"), yes: t("contact.removeYes"), run: async () => {
    await quiet("delete_contact", { id: c.id });
    await refresh({ id: null });
  } });
  const top = subhead(t("contact.title"), () => go("contacts"), c.name, company?.name,
    button(t("contact.edit"), () => contactForm(c, company?.name), { ico: "edit" }), button(t("draft.write"), () => writeEmail(c), { primary: true, ico: "email", disabled: !c.email || c.do_not_contact }));
  top.querySelector(".head").prepend(face(c.name, true));
  main.append(top);
  if (c.do_not_contact) main.append(el("p", {}, chip("bad", t("contact.dncOn"))));
  const text = el("textarea", { rows: 2, placeholder: t("note.hint"), ariaLabel: t("note.hint"), maxLength: 4000 });
  const addNote = button(t("note.add"), async () => {
    if (!text.value.trim()) return text.focus();
    try { await quiet("add_note", { contactId: c.id, dealId: null, text: text.value }); await refresh(); } catch (e) { say(String(e), true); }
  });
  const fact = (name, label, value) => el("div", {}, el("dt", {}, icon(name, 18), label), el("dd", { className: value ? "" : "quiet" }, value || t("contact.missing")));
  main.append(el("div", { className: "desk" },
    el("div", { className: "stack" },
      el("section", {}, el("h2", {}, t("today.tasks")), taskForm({ contact_id: c.id }), taskList(tasks, t("task.none"), true)),
      drafts.length ? el("section", {}, el("h2", {}, t("nav.approvals")), el("ul", { className: "rows" }, ...drafts.map(d => draftRow({ ...d, contact: "" })))) : "",
      el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("time.title")), button(t("time.log"), () => logActivity(c, deals), { ico: "phone" })), el("div", { className: "noteform" }, text, addNote), timeline(c.id))),
    el("div", { className: "stack side" },
      el("section", {}, el("h2", {}, t("contact.details")), el("dl", { className: "facts" },
        fact("email", t("contact.email"), [c.email, ...c.more_emails].filter(Boolean).join(", ")), fact("phone", t("contact.phone"), [c.phone, ...c.more_phones].filter(Boolean).join(", ")),
        c.legal ? fact("contacts", t("contact.legal"), t(`contact.legal.${c.legal}`)) : "", c.consent.state ? fact("lock", t("consent.title"), [t(`consent.${c.consent.state}`), c.consent.source, dayName(c.consent.day)].filter(Boolean).join(", ")) : "",
        c.source ? fact("lead", t("contact.source"), c.source) : "", c.tags.length ? fact("note", t("contact.tags"), c.tags.join(", ")) : "", ...fieldsOf("contact").filter(f => c.fields[f.id]).map(f => fact("note", f.name, f.kind === "date" ? dayName(c.fields[f.id]) : f.kind === "yes_no" ? t(`field.${c.fields[f.id]}`) : c.fields[f.id])), fact("clock", t("contact.since"), dayName(c.created.slice(0, 10))))),
      company ? el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("contact.company")), button(t("contact.edit"), () => companyForm(company), { flat: true, ico: "edit" })), el("dl", { className: "facts" },
        ...[["contacts", "contact.name", company.name], ["phone", "contact.phone", company.phone], ["note", "company.domain", company.domain], ["note", "company.address", company.address], ["note", "company.country", company.country], ["note", "company.tax", company.tax_id]].filter(x => x[2]).map(([ico, label, value]) => fact(ico, t(label), value)))) : "",
      el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("deal.title")), button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null, c), { ico: "add" })),
        deals.length ? el("ul", { className: "rows" }, ...deals.map(d => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => editDeal(d, c) }, d.title), el("small", {}, stageOf(d)?.name)), el("span", { className: "num" }, money(d.amount, d.currency)))))
          : el("p", { className: "quiet" }, t("deal.noneHere"))),
      el("p", { className: "danger" }, button(t("contact.removeYes"), remove, { flat: true, ico: "remove" })))));
}

export default {
  async render(main, { id } = {}) {
    // The contact may have been removed since this page was opened.
    const card = id && await quiet("contact_card", { id }).catch(() => null);
    return card ? one(main, card) : list(main);
  },
};
