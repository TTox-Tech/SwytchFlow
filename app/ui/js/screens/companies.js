// Companies: a list with the same views and filters as contacts, and one page for each.
import { blank, button, confirm, dayName, el, face, factLine, fact, form, head, money, quiet, recordPage, say, subhead } from "../ui.js";
import { S, stageOf } from "../state.js";
import { done, go, refresh } from "../app.js";
import { look } from "../frame.js";
import { list } from "../list.js";
import { views } from "../views.js";
import { contactForm } from "./contacts.js";
import { editDeal } from "./deals.js";
import { t, plural } from "../strings.js";

const shown = {};
const text = (key, label) => ({ key, label, kind: "text" });

export function companyForm(k) {
  form({ title: k ? k.name : t("company.add"), yes: t(k ? "page.save" : "company.add"), note: k ? null : t("contact.addNote"),
    fields: [{ key: "name", label: t("contact.name"), value: k?.name }, { key: "domain", label: t("company.domain"), value: k?.domain, placeholder: "example.com" }, { key: "phone", label: t("contact.phone"), type: "tel", value: k?.phone },
      { key: "address", label: t("company.address"), value: k?.address, rows: 3 }, { key: "country", label: t("company.country"), value: k?.country, hint: t("company.countryHint") }, { key: "tax_id", label: t("company.tax"), value: k?.tax_id, hint: t("company.taxHint") }],
    save: async input => { const saved = await quiet("save_company", { id: k?.id ?? null, input }); if (k) await done(); else { await refresh(); setTimeout(() => go("companies", { id: saved.id })); } } });
}

export const companyFacts = k => el("dl", { className: "facts" }, ...[["globe", "company.domain", "domain"], ["phone", "contact.phone", "phone"], ["pin", "company.address", "address"], ["flag", "company.country", "country"], ["invoice", "company.tax", "tax_id"]]
  .map(([ico, label, key]) => fact(ico, t(label), k[key], { value: k[key], save: v => quiet("save_company", { id: k.id, input: { [key]: v } }).then(() => done()) })));

const facts = ({ people_count: n, deals }) => {
  const open = deals.filter(d => stageOf(d)?.outcome === "open").length;
  return [[t("company.people"), String(n)], [t("contact.openDeals"), String(open || t("contact.noOpen"))]];
};
const people = card => card.people.length ? el("ul", { className: "rows" }, ...card.people.map(c => el("li", {}, face(c.name), el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("contacts", { id: c.id }) }, c.name), el("small", {}, c.role || c.email)))),
  card.people_count > card.people.length ? el("li", { className: "quiet small" }, t("deal.more", { n: card.people_count - card.people.length })) : null) : el("p", { className: "quiet" }, t("company.nobody"));

async function quickLook({ id }) {
  let card;
  try { card = await quiet("company_card", { id }); } catch (e) { return say(String(e), true); }
  look(card.company.name, () => go("companies", { id }), factLine(facts(card)), companyFacts(card.company), el("h3", {}, t("company.people")), people(card));
}

async function all(main) {
  const n = S.crm.summary.companies;
  main.append(head(t("company.title"), n ? plural("company.count", n) : null, button(t("company.add"), () => companyForm(null), { dark: true, ico: "add" })));
  if (!n) return main.append(blank("companies", t("company.none"), t("company.noneText")));
  const cols = [
    { key: "people", label: t("company.people"), cell: k => String(k.people || ""), num: true },
    { key: "open_deals", label: t("contact.openDeals"), cell: k => String(k.open_deals || ""), num: true, minor: true },
    { key: "domain", label: t("company.domain"), cell: k => k.domain, minor: true }, { key: "phone", label: t("contact.phone"), cell: k => k.phone, minor: true },
    { key: "country", label: t("company.country"), cell: k => k.country, minor: true }, { key: "address", label: t("company.address"), cell: k => k.address, minor: true },
    { key: "tax_id", label: t("company.tax"), cell: k => k.tax_id, minor: true }, { key: "created", label: t("contact.since"), cell: k => dayName(k.created.slice(0, 10)), minor: true },
  ], usual = ["people", "open_deals", "domain", "phone", "country"];
  const rule = (field, op, value) => ({ filter: { any: false, rules: [{ field, op, value }] } });
  const { tabs, tools } = await views({ on: "company", state: shown, cols, usual, redraw: () => go("companies", { focus: false }),
    ready: [{ key: "busy", name: t("views.busy"), look: rule("open_deals", "more", "0") }, { key: "idle", name: t("views.idle"), look: rule("open_deals", "is", "0") }],
    fields: [text("name", t("contact.name")), text("address", t("company.address")), text("country", t("company.country")), text("domain", t("company.domain")), text("phone", t("contact.phone")), text("tax_id", t("company.tax")),
      { key: "people", label: t("company.people"), kind: "number" }, { key: "open_deals", label: t("contact.openDeals"), kind: "number" }, { key: "created", label: t("contact.since"), kind: "day" }] });
  const { view, ready } = list({ command: "crm_companies", state: shown, title: t("company.title"), hint: t("company.search"), tools, open: k => go("companies", { id: k.id }), peek: quickLook,
    cols: [{ label: t("contact.name"), sort: "name", cell: k => el("span", { className: "person" }, face(k.name), el("span", {}, k.name)) }, ...cols.filter(c => (shown.columns?.length ? shown.columns : usual).includes(c.key))] });
  main.append(tabs, ...view);
  await ready;
}

function one(main, card) {
  const k = card.company;
  const remove = () => confirm({ title: t("contact.remove", { name: k.name }), text: t("company.removeText"), yes: t("company.removeYes"), run: async () => { await quiet("delete_company", { id: k.id }); await done({ id: null }); } });
  const top = subhead(t("company.title"), () => go("companies"), k.name, k.domain, button(t("contact.edit"), () => companyForm(k), { ico: "edit" }), button(t("company.addPerson"), () => contactForm(null, k.name), { dark: true, ico: "add" }));
  top.querySelector(".head").prepend(face(k.name, true));
  main.append(...recordPage(top, { facts: facts(card),
    details: [el("section", {}, el("h2", {}, t("contact.details")), companyFacts(k)), el("p", { className: "danger" }, button(t("company.removeYes"), remove, { flat: true, ico: "remove" }))],
    story: [el("section", {}, el("h2", {}, t("company.people")), people(card))],
    next: [el("section", {}, el("h2", {}, t("deal.title")), card.deals.length ? el("ul", { className: "rows" }, ...card.deals.map(d => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => editDeal(d) }, d.title),
      el("small", {}, [d.contact, stageOf(d)?.name].filter(Boolean).join(", "))), el("span", { className: "num" }, money(d.amount, d.currency))))) : el("p", { className: "quiet" }, t("deal.noneHere")))] }));
}

export default {
  async render(main, { id } = {}) {
    const card = id && await quiet("company_card", { id }).catch(() => null);
    return card ? one(main, card) : all(main);
  },
};
