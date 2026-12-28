// Above a list: ready-made and saved views, a filter by any field, and which columns to show.
import { button, confirm, el, form, icon, quiet, say } from "./ui.js";
import { fieldsOf } from "./state.js";
import { menu } from "./frame.js";
import { exportFile } from "./screens/import.js";
import { t, plural } from "./strings.js";

const OPS = { text: ["has", "has_not", "is", "is_not", "empty", "filled"], choice: ["is", "is_not", "empty", "filled"], tags: ["has", "has_not", "empty", "filled"], number: ["is", "more", "less"],
  day: ["older", "within", "ahead", "before", "after", "is", "empty", "filled"] };
const alone = op => op === "empty" || op === "filled", DAYS = ["older", "within", "ahead"];
const READ = { contact: "crm_contacts", company: "crm_companies", deal: "crm_deals" };
const KIND = { number: "number", date: "day", choice: "choice", yes_no: "choice" };
export const yesNo = () => [["yes", t("field.yes")], ["no", t("field.no")]];
/** The custom fields of a kind of record, as something to filter by. */
const own = on => fieldsOf(on).map(f => ({ key: f.id, label: f.name, kind: KIND[f.kind] ?? "text", options: f.kind === "yes_no" ? yesNo() : f.options.map(o => [o, o]) }));
const copy = x => structuredClone(x);
const NONE = { filter: { any: false, rules: [] }, sort: "", descending: false, columns: [] };
export const lookOf = s => copy({ filter: s.filter ?? NONE.filter, sort: s.sort ?? "", descending: !!s.descending, columns: s.columns ?? [] });

/** Rules a person puts together. done(filter) shows the list with them. */
function editFilter(filter, fields, done) {
  const now = copy(filter);
  if (!now.rules.length) now.rules.push({ field: fields[0].key, op: OPS[fields[0].kind][0], value: "" });
  const box = el("div", { className: "rules" });
  const paint = focus => {
    box.replaceChildren(...now.rules.map((r, i) => {
      const f = fields.find(x => x.key === r.field), kind = f?.kind ?? "text", n = i + 1;
      const what = el("select", { ariaLabel: t("filter.what", { n }), onchange: () => { r.field = what.value; r.op = OPS[fields.find(x => x.key === r.field).kind][0]; r.value = ""; paint([i, 0]); } },
        f ? null : el("option", { value: r.field, selected: true }, t("filter.gone")), ...fields.map(x => el("option", { value: x.key, selected: x === f }, x.label)));
      const how = el("select", { ariaLabel: t("filter.how", { n }), onchange: () => { r.op = how.value; r.value = ""; paint([i, 1]); } }, ...OPS[kind].map(o => el("option", { value: o, selected: o === r.op }, t(kind === "day" && o === "is" ? "filter.on" : `filter.${o}`))));
      const label = { ariaLabel: t("filter.value", { n }) };
      if (kind === "choice" && !r.value && !alone(r.op)) r.value = f.options[0]?.[0] ?? "";
      const value = alone(r.op) ? el("span", {}) : kind === "choice" ? el("select", { ...label, onchange: () => { r.value = value.value; } }, ...f.options.map(([v, name]) => el("option", { value: v, selected: v === r.value }, name)))
        : el("input", { ...label, type: kind === "day" ? DAYS.includes(r.op) ? "number" : "date" : "text", min: 0, value: r.value, oninput: () => { r.value = value.value; } });
      return el("div", { className: "rule" }, what, how, value, el("button", { type: "button", className: "flat bare", ariaLabel: t("filter.drop", { n }), onclick: () => { now.rules.splice(i, 1); paint(); } }, icon("close", 18)));
    }), button(t("filter.add"), () => { now.rules.push({ field: fields[0].key, op: OPS[fields[0].kind][0], value: "" }); paint([now.rules.length - 1, 0]); }, { flat: true, ico: "add" }));
    joined.hidden = now.rules.length < 2;
    if (focus) box.children[focus[0]].children[focus[1]].focus();
  };
  const how = el("select", { ariaLabel: t("filter.join"), onchange: () => { now.any = how.value === "any"; } }, ...["all", "any"].map(x => el("option", { value: x, selected: now.any === (x === "any") }, t(`filter.${x}`))));
  const joined = el("div", {}, how);
  paint();
  const d = confirm({ title: t("filter.title"), text: [joined, box], yes: t("filter.show"), roomy: true, extra: filter.rules.length ? [button(t("filter.clear"), () => { d.close(); done(NONE.filter); }, { flat: true })] : [],
    run: async () => { await done(now); } });
  box.querySelector("select")?.focus();
}

/** Which columns the list shows. */
export function editColumns(cols, shown, done, title = t("columns.title")) {
  const boxes = cols.map(c => el("input", { type: "checkbox", checked: shown.includes(c.key), value: c.key }));
  confirm({ title, text: el("div", { className: "choices" }, ...cols.map((c, i) => el("label", { className: "row" }, boxes[i], el("span", {}, c.label)))), yes: t("columns.show"), run: () => done(boxes.filter(b => b.checked).map(b => b.value)) });
}

/**
 * The bar of one kind of list. state is the list's own, with { view } added; ready is [{ key, name, look }];
 * cols are the columns to choose from and usual the keys shown at first; fields is what can be filtered by.
 * redraw() draws the page again with the changed state. Returns { tabs, tools }.
 */
export async function views({ on, state, ready, cols, usual, fields, redraw }) {
  const saved = await quiet("crm_views", { on });
  const all = [{ key: "", name: t("views.all"), look: NONE }, ...ready, ...saved.map(v => ({ ...v, key: v.id }))];
  let mine = all.find(v => v.key === (state.view ?? ""));
  if (!mine) { mine = all[0]; state.view = ""; }  // it was removed
  const look = lookOf(state), changed = JSON.stringify(look) !== JSON.stringify(lookOf(mine.look));
  const open = v => { Object.assign(state, copy(lookOf(v.look)), { view: v.key }); return redraw(); };
  const save = async (id, input) => { const v = await quiet("save_view", { id, on, input }); state.view = v.id; await redraw(); };
  const named = (title, id, value, extra) => form({ title, yes: t("page.save"), fields: [{ key: "name", label: t("views.name"), value, placeholder: t("views.nameHint") }], save: v => save(id, { name: v.name, ...extra }) });
  const items = () => [
    ...saved.filter(v => !v.pinned).map(v => ["list", v.name, () => open({ ...v, key: v.id })]),
    ["download", t("export.list"), () => exportFile("export_list", { on, query: { search: state.search ?? "", filter: look.filter, sort: look.sort, descending: look.descending } }, t("export.list"))],
    ["add", t("views.save"), () => named(t("views.save"), null, "", { look })],
    ...(mine.id ? [
      ...(changed ? [["check", t("views.update", { name: mine.name }), () => save(mine.id, { look }).catch(e => say(String(e), true))]] : []),
      ["edit", t("views.rename", { name: mine.name }), () => named(t("views.rename", { name: mine.name }), mine.id, mine.name)],
      [mine.pinned ? "eyeoff" : "tack", t(mine.pinned ? "views.unpin" : "views.pin", { name: mine.name }), () => save(mine.id, { pinned: !mine.pinned }).catch(e => say(String(e), true))],
      ["remove", t("views.remove", { name: mine.name }), () => confirm({ title: t("views.remove", { name: mine.name }), text: t("views.removeText"), yes: t("views.removeYes"), run: async () => { await quiet("delete_view", { id: mine.id }); await open(all[0]); } })]] : [])];
  const tabs = el("div", { className: "tabs scroller", role: "group", ariaLabel: t("views.title") },
    ...all.filter(v => !v.id || v.pinned || v === mine).map(v => el("button", { type: "button", "aria-pressed": String(v === mine), onclick: () => open(v) }, v.name)));
  const rules = look.filter.rules.length;
  const choose = button(t("views.title"), () => menu(choose, items()), { ico: "list" });
  return { tabs, tools: [
    button(rules ? plural("filter.count", rules) : t("filter.title"), () => editFilter(look.filter, [...fields, ...own(on)], async filter => {
      // Asked once before the dialog closes, so a rule that does not fit is said in it.
      if (filter.rules.length) await quiet(READ[on], { query: { filter, limit: 1 } });
      state.filter = filter;
      return redraw();
    }), { ico: "filter" }),
    button(t("columns.title"), () => editColumns(cols, look.columns.length ? look.columns : usual, columns => { state.columns = columns.join() === usual.join() ? [] : columns; return redraw(); }), { ico: "grid" }),
    choose, changed ? button(t("views.saveShort"), () => named(t("views.save"), null, "", { look }), { flat: true }) : null].filter(Boolean) };
}
