// The list every kind of record uses: search, sort, one page at a time, and the keyboard.
import { $$, el, icon, blank, button, quiet } from "./ui.js";
import { t } from "./strings.js";

/**
 * state: { search, sort, descending }, kept by the caller so the list looks the same on return.
 * cols: [{ label, cell(row), sort, num, minor }]. The first one is the record's name; a minor one goes when there is little room.
 * open(row) opens a record, peek(row) shows it beside the list.
 */
export function list({ command, state, cols, title, hint, open, peek }) {
  const search = el("input", { type: "search", value: state.search ?? "", placeholder: hint, ariaLabel: hint });
  const body = el("tbody", {}), more = el("div", {}), note = el("div", { role: "status" });
  let asked = 0, wait;

  const row = r => {
    const cells = cols.map((c, i) => {
      const content = c.cell(r);
      return el("td", { className: [c.num && "num", c.minor && "minor"].filter(Boolean).join(" ") }, i ? content
        : el("button", { type: "button", className: "link rowname", onclick: () => open(r) }, content));
    });
    return el("tr", { onclick: ev => { if (!ev.target.closest("button") && !String(getSelection())) open(r); } }, ...cells,
      el("td", { className: "act" }, el("button", { type: "button", className: "flat bare", ariaLabel: t("list.look", { name: r.name }), title: t("list.lookShort"), onclick: () => peek(r) }, icon("eye", 20))));
  };
  const read = async after => {
    const mine = ++asked;
    let page;
    try { page = await quiet(command, { query: { search: state.search ?? "", sort: state.sort ?? "", descending: !!state.descending, after: after ?? null } }); }
    catch (e) {
      if (mine === asked) note.replaceChildren(blank("alert", t("page.failed"), String(e), button(t("page.again"), () => read(after))));
      return;
    }
    if (mine !== asked) return;  // something else was typed since
    if (!after) body.replaceChildren();
    body.append(...page.rows.map(row));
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
  return { ready: read(), view: [el("div", { className: "toolbar" }, el("span", { className: "find" }, icon("search", 18), search), sorter),
    el("div", { className: "scroller", tabIndex: 0, role: "region", ariaLabel: title }, el("table", { className: "list" },
      el("caption", { className: "sr" }, title), el("thead", {}, el("tr", {}, ...heads, el("td", { className: "act" }))), body)), note, more] };
}
