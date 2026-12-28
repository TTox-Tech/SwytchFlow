// Contacts: a list you can search, and one page for each person.
import { el, button, chip, confirm, dayName, form, head, line, lines, money, quiet, say, subhead, table, when } from "../ui.js";
import { S, companyOf, contactOf, dealWord, isOpen, stageOf } from "../state.js";
import { go, refresh } from "../app.js";
import { editDeal } from "./deals.js";
import { draftRow } from "./approvals.js";
import { taskForm, taskList } from "./today.js";
import { t, plural } from "../strings.js";

let query = "";

function contactForm(c) {
  form({
    title: t(c ? "contact.edit" : "contact.add"), yes: t(c ? "page.save" : "contact.add"), note: c ? null : t("contact.addNote"),
    fields: [
      { key: "name", label: t("contact.name"), value: c?.name },
      { key: "email", label: t("contact.email"), type: "email", value: c?.email },
      { key: "phone", label: t("contact.phone"), type: "tel", value: c?.phone },
      { key: "company", label: t("contact.company"), value: companyOf(c) },
      { key: "source", label: t("contact.source"), value: c?.source, placeholder: t("contact.sourceHint") },
      { key: "tags", label: t("contact.tags"), value: c?.tags.join(", "), hint: t("contact.tagsHint") },
      { key: "do_not_contact", label: t("contact.dnc"), type: "checkbox", value: c?.do_not_contact },
    ],
    save: async v => {
      const saved = await quiet("save_contact", { id: c?.id ?? null, input: { ...v, tags: v.tags.split(",").map(x => x.trim()).filter(Boolean) } });
      if (c) await refresh(); else { await refresh(); setTimeout(() => go("contacts", { id: saved.id })); }
    },
  });
}
export const addContact = () => contactForm(null);

const matches = (c, q) => [c.name, c.email, c.phone, companyOf(c), c.source, ...c.tags].join(" ").toLowerCase().includes(q);

function list(main) {
  const all = S.crm.contacts;
  main.append(head(t("contact.title"), all.length ? plural("contact.count", all.length) : null, button(t("contact.add"), addContact, { primary: true })));
  if (!all.length) { main.append(el("div", { className: "box start" }, el("h2", {}, t("contact.none")), el("p", { className: "quiet" }, t("contact.noneText")))); return; }
  const search = el("input", { type: "search", value: query, placeholder: t("contact.search"), ariaLabel: t("contact.search") });
  const box = el("div", {});
  const paint = () => {
    const q = query.trim().toLowerCase(), found = q ? all.filter(c => matches(c, q)) : all;
    const open = new Map();
    for (const d of S.crm.deals) if (isOpen(d)) open.set(d.contact_id, (open.get(d.contact_id) ?? 0) + 1);
    // A very long list is cut: searching is quicker than scrolling through it.
    box.replaceChildren(found.length ? el("div", { className: "box" }, table([t("contact.name"), t("contact.company"), t("contact.email"), t("contact.phone"), `#${t("contact.openDeals")}`],
      found.slice(0, 200).map(c => [el("button", { type: "button", className: "link rowname", onclick: () => go("contacts", { id: c.id }) }, c.name), companyOf(c), c.email, c.phone, { num: open.get(c.id) ?? "" }]), t("contact.title"))) : el("p", { className: "quiet" }, t("contact.noMatch")),
    found.length > 200 ? el("p", { className: "quiet small" }, t("contact.cut", { n: 200, all: found.length })) : "");
  };
  search.oninput = () => { query = search.value; paint(); };
  main.append(el("div", { className: "toolbar" }, search), box);
  paint();
}

/** Write an email to this contact. It becomes a draft that waits for approval like any other. */
function writeEmail(c) {
  form({ title: t("draft.writeTo", { name: c.name }), yes: t("draft.save"), note: t("draft.saveNote"),
    fields: [{ key: "subject", label: t("draft.subject") }, { key: "body", label: t("draft.body"), rows: 8 }],
    save: async v => { await quiet("draft_email", { contactId: c.id, dealId: null, ...v }); say(t("draft.saved")); await refresh(); } });
}

async function one(main, c) {
  const notes = await quiet("contact_notes", { id: c.id }).catch(() => []);
  const deals = S.crm.deals.filter(d => d.contact_id === c.id), tasks = S.crm.tasks.filter(x => x.contact_id === c.id), drafts = S.crm.drafts.filter(d => d.contact_id === c.id);
  const remove = () => confirm({ title: t("contact.remove", { name: c.name }), text: t("contact.removeText"), note: t("contact.removeNote"), yes: t("contact.removeYes"), run: async () => {
    await quiet("delete_contact", { id: c.id });
    await refresh({ id: null });
  } });
  main.append(subhead(t("contact.title"), () => go("contacts"), c.name, companyOf(c),
    button(t("contact.edit"), () => contactForm(c)), button(t("draft.write"), () => writeEmail(c), { primary: true, disabled: !c.email || c.do_not_contact })));
  if (c.do_not_contact) main.append(el("p", {}, chip("bad", t("contact.dncOn"))));
  const text = el("textarea", { rows: 2, placeholder: t("note.hint"), ariaLabel: t("note.hint"), maxLength: 4000 });
  const addNote = button(t("note.add"), async () => {
    if (!text.value.trim()) return text.focus();
    try { await quiet("add_note", { contactId: c.id, dealId: null, text: text.value }); await refresh(); } catch (e) { say(String(e), true); }
  });
  main.append(el("div", { className: "twocol wide" },
    el("div", { className: "stack" },
      el("section", {}, el("h2", {}, t("contact.details")), lines(
        line(t("contact.email"), c.email || t("contact.missing")), line(t("contact.phone"), c.phone || t("contact.missing")),
        c.source ? line(t("contact.source"), c.source) : "", c.tags.length ? line(t("contact.tags"), c.tags.join(", ")) : "", line(t("contact.since"), dayName(c.created.slice(0, 10))))),
      el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, t("deal.title")), button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null, c.id))),
        deals.length ? el("ul", { className: "rows" }, ...deals.map(d => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => editDeal(d) }, d.title), el("small", {}, stageOf(d)?.name)), el("span", { className: "num" }, money(d.amount, d.currency)))))
          : el("p", { className: "quiet" }, t("deal.noneHere")))),
    el("div", { className: "stack" },
      el("section", {}, el("h2", {}, t("today.tasks")), taskForm({ contact_id: c.id }), taskList(tasks, t("task.none"))),
      drafts.length ? el("section", {}, el("h2", {}, t("nav.approvals")), el("ul", { className: "rows" }, ...drafts.map(draftRow))) : "",
      el("section", {}, el("h2", {}, t("note.title")), el("div", { className: "noteform" }, text, addNote),
        el("ul", { className: "rows" }, ...notes.map(x => el("li", {}, el("div", { className: "grow" }, el("p", { className: "said" }, x.text), el("small", {}, when(x.created))))))))),
    el("p", { className: "danger" }, button(t("contact.removeYes"), remove, { flat: true })));
}

export default {
  async render(main, { id } = {}) {
    const c = id && contactOf(id);
    if (c) return one(main, c);
    list(main);
  },
};
