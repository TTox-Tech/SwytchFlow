// Bring in a list: choose a file, see what each column becomes and what will happen, then import.
// Every choice asks the app again, and it answers with the numbers the import itself would give.
import { blank, button, busy, confirm, el, head, icon, n, packed, quiet, say, table } from "../ui.js";
import { S, dealWord, fieldsOf, load } from "../state.js";
import { done, go } from "../app.js";
import { t, plural } from "../strings.js";

const PERSON = ["name", "first", "last", "email", "phone", "role", "source", "tags", "note", "do_not_contact"], COMPANY = ["company", "domain", "address", "country", "tax_id"], DEAL = ["deal", "amount", "currency", "stage", "closes"];
let file = null, seen = null;  // the file in hand and what the app said about it; both go when it is imported

const ask = (command, how, sheet = seen?.sheet || null) => packed(JSON.stringify({ name: file.name, sheet, how }), file).then(body => quiet(command, body));

/** Where a column can go, in groups. */
function target(value, change, label) {
  const own = on => fieldsOf(on).map(f => [`field:${f.id}`, f.name]);
  const group = (name, items) => el("optgroup", { label: name }, ...items.map(([v, text]) => el("option", { value: v, selected: v === value }, text)));
  const said = list => list.map(k => [k, t(`import.to.${k}`)]);
  const pick = el("select", { ariaLabel: label, onchange: () => change(pick.value) }, el("option", { value: "", selected: !value }, t("import.leave")), el("option", { value: "new", selected: value === "new" }, t("import.new")),
    group(t("import.person"), [...said(PERSON), ...own("contact")]), group(t("contact.company"), said(COMPANY)), group(dealWord(), [...said(DEAL), ...own("deal")]));
  return pick;
}

const COUNTS = ["new", "filled", "same", "companies", "deals", "skipped"];
const outcome = x => el("ul", { className: "outcome" }, ...COUNTS.filter(k => x[k] || k === "new").map(k => el("li", { className: k === "skipped" ? "bad" : "" }, el("strong", {}, n(x[k])), " ", plural(`import.${k}`, x[k]))));

function issues(x) {
  const save = button(t("import.saveIssues"), ev => busy(ev.currentTarget, async () => {
    const path = await quiet("save_report", { rows: [["row", "column", "value", "why"].map(k => t(`import.${k}`)), ...x.issues_named.map(i => [String(i.row), i.column, i.value, i.why])] });
    say(t("export.saved", { path }));
  }), { ico: "download" });
  return el("section", {}, el("div", { className: "sectionhead" }, el("h2", {}, plural("import.issues", x.issues)), save), el("p", { className: "quiet small" }, t(x.issues > x.issues_named.length ? "import.issuesMany" : "import.issuesText", { n: x.issues_named.length })),
    el("div", { className: "issues" }, table([`#${t("import.row")}`, t("import.column"), t("import.value"), t("import.why")], x.issues_named.map(i => [{ num: i.row }, i.column, { note: i.value }, i.why]), t("import.issuesTitle"))));
}

export default {
  async render(main) {
    const out = el("p", { role: "status", className: "bad" }), body = el("div", { className: "stack" });
    const input = el("input", { type: "file", accept: ".csv,.tsv,.txt,.xlsx", className: "sr", tabIndex: -1, ariaLabel: t("import.choose"), onchange: () => input.files[0] && take(input.files[0]) });
    const choose = (opts = {}) => button(t(file ? "import.other" : "import.choose"), () => { input.value = ""; input.click(); }, { ico: "upload", ...opts });
    let asked = 0;
    /** Ask what these choices do. The answer to an older question is dropped. */
    const look = async (how, sheet) => {
      const mine = ++asked;
      out.textContent = "";
      body.classList.add("waiting");
      try {
        const x = await ask("look_at_import", how, sheet);
        if (mine === asked) seen = x;
      } catch (e) {
        if (mine !== asked) return;
        out.textContent = String(e);
        if (!seen) file = null;
      }
      if (mine === asked) { body.classList.remove("waiting"); paint(); }
    };
    const take = f => { file = f; seen = null; return look(null, null); };
    const change = part => look({ ...seen.how, ...part });

    const start = () => {
      const zone = el("div", { className: "dropzone", ondragover: ev => { ev.preventDefault(); zone.classList.add("over"); }, ondragleave: () => zone.classList.remove("over"), ondrop: ev => { ev.preventDefault(); const [f] = ev.dataTransfer.files; if (f) take(f); } },
        icon("sheet", 32), el("h2", {}, t("import.drop")), el("p", { className: "quiet" }, t("import.kinds")), choose({ primary: true }));
      return [zone, el("section", {}, el("h2", {}, t("import.from")), el("ul", { className: "rows" }, ...["excel", "hubspot", "salesforce", "sap", "zoho", "google"].map(k => el("li", {}, icon({ excel: "sheet", google: "contacts" }[k] ?? "lead", 18), el("div", { className: "grow" }, el("strong", {}, t(`import.from.${k}`)), el("small", {}, t(`import.from.${k}Text`))))))),
        el("p", { className: "quiet small" }, icon("lock", 14), " ", t("import.local"))];
    };

    const review = () => {
      const x = seen, how = x.how;
      const set = (i, to) => change({ columns: how.columns.map((c, at) => at === i ? to : c) });
      const field = (label, control, hint) => el("label", { className: "field" }, el("span", {}, label), control, hint ? el("small", {}, hint) : null);
      const pick = (value, options, run) => { const s = el("select", { onchange: () => run(s.value) }, ...options.map(([v, text]) => el("option", { value: v, selected: v === value }, text))); return s; };
      const tag = el("input", { type: "text", value: how.tag, maxLength: 40, placeholder: t("import.tagHint"), oninput: () => { how.tag = tag.value; } });
      const run = button(plural("import.run", x.rows - x.skipped), ev => busy(ev.currentTarget, async () => {
        out.textContent = "";
        try { await ask("import_records", how); } catch (e) { out.textContent = String(e); return; }
        file = seen = null;
        await load();
        await done({ id: null, same: null }, "contacts");
      }), { primary: true, disabled: !!x.problem || x.rows === x.skipped });
      const left = how.columns.filter((c, i) => !c && x.sample[i].length).length;
      return [
        el("div", { className: "chosenfile" }, icon("sheet", 20), el("strong", {}, file.name), el("small", {}, plural("import.rows", x.rows)),
          x.sheets.length > 1 ? el("label", { className: "row" }, el("span", {}, t("import.sheet")), pick(x.sheet, x.sheets.map(s => [s, s]), s => look(null, s))) : "", choose({ flat: true })),
        el("section", { className: "needs" }, el("div", { className: "sectionhead" }, el("h2", {}, t("import.will")), run), x.problem ? el("p", { className: "bad" }, x.problem) : outcome(x), el("p", { className: "quiet small" }, t("import.undo"))),
        el("section", {}, el("h2", {}, t("import.columns")), el("p", { className: "quiet small" }, left ? plural("import.left", left) : t("import.allUsed")),
          el("ul", { className: "columns" }, ...x.head.map((h, i) => el("li", { className: how.columns[i] ? "" : "off" }, el("div", {}, el("strong", {}, h || t("import.noName", { n: i + 1 })), el("small", {}, x.sample[i].join(" · ") || t("import.empty"))), icon("right", 16), target(how.columns[i], to => set(i, to), t("import.goes", { name: h || i + 1 })))))),
        el("section", {}, el("h2", {}, t("import.rules")), el("div", { className: "choicerow" },
          field(t("import.known"), pick(how.fill ? "fill" : "leave", [["fill", t("import.fill")], ["leave", t("import.leaveKnown")]], v => change({ fill: v === "fill" })), t("import.knownText")),
          x.dates ? field(t("import.dates"), pick(how.month_first ? "month" : "day", [["day", t("import.dayFirst")], ["month", t("import.monthFirst")]], v => change({ month_first: v === "month" }))) : "",
          field(t("import.tag"), tag, t("import.tagText")))),
        x.issues ? issues(x) : ""];
    };
    // The place in the page stays, so the next column can be changed right away.
    const paint = () => {
      const at = document.activeElement?.getAttribute("aria-label");
      body.replaceChildren(...(file && seen ? review() : start()));
      if (at) body.querySelector(`[aria-label="${CSS.escape(at)}"]`)?.focus();
    };
    main.append(head(t("import.title"), t("import.text"), button(t("page.cancel"), () => { file = seen = null; go("contacts"); }, { flat: true })), input, out, body);
    paint();
  },
};

/** Save a list, or everything, in a format other programs read. */
export function exportFile(command, args, title) {
  confirm({ title, text: t(command === "export_all" ? "export.allText" : "export.listText"), note: t("export.open"), yes: t("export.yes"), run: async () => {
    const path = await quiet(command, args);
    // This dialog closes first.
    setTimeout(() => confirm({ title: t("export.done"), text: el("code", {}, path), yes: t("page.close"), no: null, run: () => {} }));
  } });
}

/** The first choice after the business: whose data to start with. */
export const begin = {
  render(main) {
    const out = el("p", { role: "status", className: "small bad" });
    const way = (ico, key, run) => el("button", { type: "button", className: "way", onclick: ev => busy(ev.currentTarget, async () => { out.textContent = ""; try { await run(); } catch (e) { out.textContent = String(e); } }) }, icon(ico, 24), el("span", {}, el("strong", {}, t(`begin.${key}`)), el("small", {}, t(`begin.${key}Text`))));
    main.append(el("div", { className: "setup" }, el("div", { className: "wordmark", role: "img", ariaLabel: "SwytchFlow" }), el("h1", { id: "screen-title" }, t("begin.title")), el("p", { className: "quiet" }, t("begin.text", { name: S.crm.business.name })),
      way("upload", "import", () => go("import")), way("play", "sample", async () => { await quiet("add_samples"); await load(); await go("today"); }), way("add", "empty", () => go("today")), out));
  },
};
