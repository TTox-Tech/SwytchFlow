// The list every kind of record uses: search, sort, one page at a time, and the keyboard.
import { $$, el, icon, blank, button, quiet, reveal } from "./ui.js";
import { t, plural } from "./strings.js";

/**
 * state: { search, filter, sort, descending }, kept by the caller so the list looks the same on return.
 * cols: [{ label, cell(row), sort, num, minor }]. The first one is the record's name; a minor one goes when there is little room.
 * tools: more buttons beside the search. bulk: [{ label, ico, exactly, run(ids) }], what can be done to the ticked ones.
 * name(row) is what it is called. open(row) opens a record, peek(row) shows it beside the list.
 */
export function list({ command, state, cols, title, hint, tools = [], bulk, open, peek, name = r => r.name }) {
  const search = el("input", { type: "search", value: state.search ?? "", placeholder: hint, ariaLabel: hint });
  const body = el("tbody", {}), more = el("div", {}), note = el("div", { role: "status" });
  let asked = 0, wait;
  // What is ticked, and what can be done with it.
  const ticked = new Set(), chosen = el("div", { className: "chosen", role: "region", ariaLabel: t("list.chosen") }), boxes = () => $$("input.tick", body);
  const mark = () => {
    chosen.replaceChildren(...(ticked.size ? [el("strong", {}, plural("list.ticked", ticked.size)), ...bulk.filter(b => !b.exactly || b.exactly === ticked.size).map(b => button(b.label, () => b.run([...ticked]), { ico: b.ico })), button(t("list.untick"), () => { ticked.clear(); mark(); }, { flat: true })] : []));
    boxes().forEach(b => { b.checked = ticked.has(b.value); });
    every.checked = ticked.size > 0 && boxes().every(b => b.checked);
  };
  const tick = r => el("td", { className: "tickcell" }, el("input", { type: "checkbox", className: "tick", value: r.id, ariaLabel: t("list.tick", { name: reveal(name(r)) }), onchange: ev => { if (ev.target.checked) ticked.add(r.id); else ticked.delete(r.id); mark(); } }));
  const every = el("input", { type: "checkbox", ariaLabel: t("list.tickAll"), onchange: () => { for (const b of boxes()) if (every.checked) ticked.add(b.value); else ticked.delete(b.value); mark(); } });

  const row = r => {
    const cells = cols.map((c, i) => {
      const content = c.cell(r);
      return el("td", { className: [c.num && "num", c.minor && "minor"].filter(Boolean).join(" ") }, i ? content
        : el("button", { type: "button", className: "link rowname", onclick: () => open(r) }, content));
    });
    return el("tr", { onclick: ev => { if (!ev.target.closest("button, input, select, .tickcell") && !String(getSelection())) open(r); } }, bulk ? tick(r) : null, ...cells,
      el("td", { className: "act" }, el("button", { type: "button", className: "flat bare", ariaLabel: t("list.look", { name: name(r) }), title: t("list.lookShort"), onclick: () => peek(r) }, icon("eye", 20))));
  };
  const read = async after => {
    const mine = ++asked;
    let page;
    try { page = await quiet(command, { query: { search: state.search ?? "", filter: state.filter ?? { rules: [] }, sort: state.sort ?? "", descending: !!state.descending, after: after ?? null } }); }
    catch (e) {
      if (mine === asked) note.replaceChildren(blank("alert", t("page.failed"), String(e), button(t("page.again"), () => read(after))));
      return;
    }
    if (mine !== asked) return;  // something else was typed since
    if (!after) { body.replaceChildren(); ticked.clear(); }
    body.append(...page.rows.map(row));
    if (bulk) mark();
    note.replaceChildren(body.children.length ? "" : el("p", { className: "quiet" }, t("list.none")));
    more.replaceChildren(page.next ? button(t("page.more"), () => read(page.next)) : "");
  };
  const sortBy = (sort, descending) => { Object.assign(state, { sort, descending }); arrows(); read(); };
  // Where a column has no room, its order is still here.
  const sorter = el("select", { className: "sorter", ariaLabel: t("list.sort"), onchange: () => { const [sort, down] = sorter.value.split(" "); sortBy(sort, !!down); } },
    el("option", { value: "" }, t("list.sort")), ...cols.filter(c => c.sort).flatMap(c => [el("option", { value: c.sort }, t("list.up", { name: c.label })), el("option", { value: `${c.sort} down` }, t("list.down", { name: c.label }))]));
  const heads = cols.map(c => {
    const th = el("th", { scope: "col", className: [c.num && "num", c.minor && "minor"].filter(Boolean).join(" ") }, c.sort ? "" : c.label);
    if (c.sort) th.append(el("button", { type: "button", className: "flat", onclick: () => sortBy(c.sort, state.sort === c.sort && !state.descending) }, c.label, el("span", { className: "arrow" })));
    return th;
  });
  const arrows = () => cols.forEach((c, i) => {
    if (!c.sort) return;
    const on = state.sort === c.sort;
    if (on) sorter.value = c.sort + (state.descending ? " down" : "");
    heads[i].setAttribute("aria-sort", on ? state.descending ? "descending" : "ascending" : "none");
    heads[i].querySelector(".arrow").replaceChildren(on ? icon(state.descending ? "down" : "up", 14) : "");
  });
  search.oninput = () => { state.search = search.value; clearTimeout(wait); wait = setTimeout(read, 120); };
  // Up and down move from name to name; from the search box, down goes into the list.
  const names = () => $$(".rowname", body);
  search.onkeydown = ev => { if (ev.key === "ArrowDown") { ev.preventDefault(); names()[0]?.focus(); } };
  body.onkeydown = ev => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[ev.key], all = names(), at = all.indexOf(ev.target);
    if (!step || at < 0) return;
    ev.preventDefault();
    (at + step < 0 ? search : all[at + step])?.focus();
  };
  arrows();
  return { ready: read(), view: [el("div", { className: "toolbar" }, el("span", { className: "find" }, icon("search", 18), search), sorter, ...tools), chosen,
    el("div", { className: "scroller", tabIndex: 0, role: "region", ariaLabel: title }, el("table", { className: "list" },
      el("caption", { className: "sr" }, title), el("thead", {}, el("tr", {}, bulk ? el("td", { className: "tickcell" }, every) : null, ...heads, el("td", { className: "act" }))), body)), note, more] };
}
