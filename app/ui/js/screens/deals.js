// Deals on a board: one column for each stage of this business. Move one by dragging it or with its menu.
import { el, icon, button, confirm, face, form, head, money, moneys, quiet, say } from "../ui.js";
import { S, contactOf, companyOf, dealOf, dealWord, stageOf } from "../state.js";
import { go, refresh } from "../app.js";
import { t, plural } from "../strings.js";

const move = async (deal, stage) => {
  if (deal.stage === stage) return;
  try { await quiet("save_deal", { id: deal.id, input: { stage } }); await refresh(); } catch (e) { say(String(e), true); await refresh(); }
};

/** Add a deal, or change one. */
export function editDeal(d, contactId = null) {
  const b = S.crm.business;
  if (!S.crm.contacts.length) { say(t("deal.contactFirst")); return go("contacts"); }
  const extra = d ? [button(t("deal.remove"), () => confirm({ title: t("deal.removeTitle", { title: d.title }), text: t("deal.removeText"), yes: t("deal.remove"), run: async () => { await quiet("delete_deal", { id: d.id }); await refresh(); } }), { flat: true })] : [];
  form({
    title: d ? d.title : t("deal.addOne", { deal: dealWord() }), yes: t(d ? "page.save" : "deal.add"), extra,
    fields: [
      { key: "title", label: t("deal.name"), value: d?.title, placeholder: t("deal.nameHint") },
      { key: "contact_id", label: t("deal.contact"), value: d?.contact_id ?? contactId ?? S.crm.contacts[0].id, options: S.crm.contacts.map(c => [c.id, [c.name, companyOf(c)].filter(Boolean).join(", ")]) },
      { key: "amount", label: t("deal.amount"), value: d?.amount == null ? "" : String(d.amount / 100), hint: t("deal.amountHint") },
      { key: "currency", label: t("business.currency"), value: d?.currency ?? b.currency, options: S.crm.currencies.map(c => [c, t(`currency.${c}`)]) },
      { key: "stage", label: t("deal.stage"), value: d?.stage ?? b.stages[0].id, options: b.stages.map(s => [s.id, s.name]) },
      ...b.fields.map(f => ({ key: `field:${f}`, label: f, value: d?.fields[f] })),
    ],
    save: async v => {
      const fields = Object.fromEntries(b.fields.map(f => [f, v[`field:${f}`]]));
      await quiet("save_deal", { id: d?.id ?? null, input: { title: v.title, contact_id: v.contact_id, amount: v.amount, currency: v.currency, stage: v.stage, fields } });
      await refresh();
    },
  });
}

function card(d) {
  const who = contactOf(d.contact_id), b = S.crm.business;
  const stage = el("select", { ariaLabel: t("deal.stageOf", { title: d.title }), onchange: () => { stage.blur(); move(d, stage.value); } }, ...b.stages.map(s => el("option", { value: s.id, selected: s.id === d.stage }, s.name)));
  const days = Math.floor((Date.now() - new Date(d.stage_since)) / 864e5);
  const c = el("li", { className: "dealcard", draggable: true, ondragstart: ev => { ev.dataTransfer.setData("text/plain", d.id); ev.dataTransfer.effectAllowed = "move"; } },
    el("button", { type: "button", className: "link rowname", onclick: () => editDeal(d) }, d.title),
    el("div", { className: "num amount" }, money(d.amount, d.currency) || t("deal.noAmount")),
    el("div", { className: "dealfoot" }, face(who?.name), el("small", { className: "grow" }, who?.name ?? ""), days > 0 ? el("small", { className: "age" }, icon("clock", 14), plural("deal.days", days)) : null),
    stage);
  return c;
}

export default {
  render(main) {
    const b = S.crm.business, deals = S.crm.deals;
    main.append(head(t("deal.title"), moneys(S.crm.summary.open_value) ? t("deal.openValue", { value: moneys(S.crm.summary.open_value) }) : null, button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null), { primary: true, ico: "add" })));
    main.append(el("div", { className: "board", tabIndex: 0, role: "region", ariaLabel: t("deal.title") }, ...b.stages.map(s => {
      const here = deals.filter(d => stageOf(d)?.id === s.id), sum = {};
      for (const d of here) if (d.amount != null) sum[d.currency] = (sum[d.currency] ?? 0) + d.amount;
      const col = el("section", { className: `col ${s.outcome}`, ariaLabel: s.name },
        el("header", {}, el("h2", {}, s.name), el("span", { className: "quiet num" }, String(here.length))),
        el("small", {}, moneys(sum) || " "),
        here.length ? el("ul", {}, ...here.map(card)) : null);
      col.ondragover = ev => { ev.preventDefault(); col.classList.add("over"); };
      col.ondragleave = ev => { if (!col.contains(ev.relatedTarget)) col.classList.remove("over"); };
      col.ondrop = ev => { ev.preventDefault(); col.classList.remove("over"); const d = dealOf(ev.dataTransfer.getData("text/plain")); if (d) move(d, s.id); };
      return col;
    })));
  },
};
