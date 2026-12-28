// Deals on a board: one column for each stage of this business. Move one by dragging it or with its menu.
import { el, icon, button, confirm, face, form, head, money, moneys, quiet, say } from "../ui.js";
import { S, dealWord, fieldsOf } from "../state.js";
import { go, refresh } from "../app.js";
import { t, plural } from "../strings.js";

let shown = null;  // the pipeline on the board
/** Steps to choose from, with the pipeline in front once there is more than one. */
const stepOptions = b => b.stages.map(s => [s.id, b.pipelines.length > 1 ? `${b.pipelines.find(p => p.id === s.pipeline)?.name}: ${s.name}` : s.name]);

const INPUT = { number: "text", date: "date", link: "url", text: "text" };
/** The form field for a custom field, and what was typed in all of them. */
export const fieldInput = (f, value) => ({ key: `field:${f.id}`, label: f.name, value: value ?? "", type: INPUT[f.kind],
  options: f.kind === "choice" ? [["", ""], ...new Set([...f.options, ...(value ? [value] : [])])].map(o => Array.isArray(o) ? o : [o, o]) : f.kind === "yes_no" ? [["", ""], ["yes", t("field.yes")], ["no", t("field.no")]] : null });
export const fieldValues = (fields, typed) => Object.fromEntries(fields.map(f => [f.id, typed[`field:${f.id}`]]));

const move = async (deal, stage) => {
  if (deal.stage === stage) return;
  try { await quiet("save_deal", { id: deal.id, input: { stage } }); await refresh(); } catch (e) { say(String(e), true); await refresh(); }
};

/** Add a deal, or change one. */
export async function editDeal(d, contact = null) {
  const b = S.crm.business, fields = fieldsOf("deal");
  // shortcut: offers the first 200 contacts, until the shared search box can pick a record.
  const people = (await quiet("crm_contacts", { query: { limit: 200 } })).rows, own = contact ?? (d && { id: d.contact_id, name: d.contact });
  if (own && !people.some(c => c.id === own.id)) people.unshift(own);
  if (!people.length) { say(t("deal.contactFirst")); return go("contacts"); }
  const extra = d ? [button(t("deal.remove"), () => confirm({ title: t("deal.removeTitle", { title: d.title }), text: t("deal.removeText"), yes: t("deal.remove"), run: async () => { await quiet("delete_deal", { id: d.id }); await refresh(); } }), { flat: true })] : [];
  form({
    title: d ? d.title : t("deal.addOne", { deal: dealWord() }), yes: t(d ? "page.save" : "deal.add"), extra,
    fields: [
      { key: "title", label: t("deal.name"), value: d?.title, placeholder: t("deal.nameHint") },
      { key: "contact_id", label: t("deal.contact"), value: own?.id ?? people[0].id, options: people.map(c => [c.id, [c.name, c.company].filter(Boolean).join(", ")]) },
      { key: "amount", label: t("deal.amount"), value: d?.amount == null ? "" : String(d.amount / 100), hint: t("deal.amountHint") },
      { key: "currency", label: t("business.currency"), value: d?.currency ?? b.currency, options: S.crm.currencies.map(c => [c, t(`currency.${c}`)]) },
      { key: "stage", label: t("deal.stage"), value: d?.stage ?? b.stages.find(s => s.outcome === "open" && s.pipeline === (shown ?? s.pipeline))?.id, options: stepOptions(b) },
      ...fields.map(f => fieldInput(f, d?.fields[f.id])),
    ],
    save: async v => {
      await quiet("save_deal", { id: d?.id ?? null, input: { title: v.title, contact_id: v.contact_id, amount: v.amount, currency: v.currency, stage: v.stage, fields: fieldValues(fields, v) } });
      await refresh();
    },
  });
}

function card(d) {
  const b = S.crm.business;
  const stage = el("select", { ariaLabel: t("deal.stageOf", { title: d.title }), onchange: () => { stage.blur(); move(d, stage.value); } }, ...stepOptions(b).map(([id, name]) => el("option", { value: id, selected: id === d.stage }, name)));
  const days = Math.floor((Date.now() - new Date(d.stage_since)) / 864e5), limit = b.stages.find(s => s.id === d.stage)?.stale_days, stuck = limit && days >= limit;
  const c = el("li", { className: "dealcard", draggable: true, ondragstart: ev => { ev.dataTransfer.setData("text/plain", d.id); ev.dataTransfer.effectAllowed = "move"; } },
    el("button", { type: "button", className: "link rowname", onclick: () => editDeal(d) }, d.title),
    el("div", { className: "num amount" }, money(d.amount, d.currency) || t("deal.noAmount")),
    el("div", { className: "dealfoot" }, face(d.contact), el("small", { className: "grow" }, d.contact), days > 0 ? el("small", { className: stuck ? "age bad" : "age" }, icon("clock", 14), stuck ? t("deal.stuck", { days: plural("deal.days", days) }) : plural("deal.days", days)) : null),
    stage);
  return c;
}

export default {
  async render(main) {
    const b = S.crm.business, columns = await quiet("crm_board", { pipeline: (b.pipelines.find(p => p.id === shown) ?? b.pipelines[0]).id });
    main.append(head(t("deal.title"), moneys(S.crm.summary.open_value) ? t("deal.openValue", { value: moneys(S.crm.summary.open_value) }) : null, button(t("deal.addOne", { deal: dealWord() }), () => editDeal(null), { primary: true, ico: "add" })));
    if (b.pipelines.length > 1) main.append(el("div", { className: "toolbar" }, el("select", { ariaLabel: t("pipe.show"), onchange: ev => { shown = ev.target.value; ev.target.blur(); refresh(); } },
      ...b.pipelines.map(p => el("option", { value: p.id, selected: p.id === shown }, p.name)))));
    main.append(el("div", { className: "board", tabIndex: 0, role: "region", ariaLabel: t("deal.title") }, ...columns.map(({ stage, count, value, deals: here }) => {
      const s = b.stages.find(x => x.id === stage);
      const col = el("section", { className: `col ${s.outcome}`, ariaLabel: s.name },
        el("header", {}, el("h2", {}, s.name), el("span", { className: "quiet num" }, String(count))),
        el("small", {}, moneys(value) || " "),
        here.length ? el("ul", {}, ...here.map(card), count > here.length ? el("li", { className: "quiet small" }, t("deal.more", { n: count - here.length })) : null) : null);
      col.ondragover = ev => { ev.preventDefault(); col.classList.add("over"); };
      col.ondragleave = ev => { if (!col.contains(ev.relatedTarget)) col.classList.remove("over"); };
      col.ondrop = ev => { ev.preventDefault(); col.classList.remove("over"); const d = columns.flatMap(c => c.deals).find(x => x.id === ev.dataTransfer.getData("text/plain")); if (d) move(d, s.id); };
      return col;
    })));
  },
};
