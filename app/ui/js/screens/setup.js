// What comes before the app: a keychain that does not open, and the first question, "what is your business?"
import { el, button, busy, quiet } from "../ui.js";
import { S } from "../state.js";
import { go, start } from "../app.js";
import { t } from "../strings.js";

/** A page of its own in the middle of the window. */
export const page = (title, text, ...body) => el("div", { className: "setup" }, el("div", { className: "wordmark", role: "img", ariaLabel: "SwytchFlow" }),
  el("h1", { id: "screen-title" }, title), text ? el("p", { className: "quiet" }, text) : null, ...body);

export const locked = {
  render(main, { why } = {}) {
    main.append(page(t(why ? "lock.openTitle" : "lock.title"), why ?? t("lock.text"),
      button(t("lock.again"), ev => busy(ev.currentTarget, start), { primary: true }),
      el("p", { className: "quiet small" }, t("lock.note")),
      why ? null : el("details", { className: "small quiet" }, el("summary", {}, t("lock.none")), el("p", {}, t("lock.noneText")))));
  },
};

/** Name, kind of business and currency. Used at the first start and from Settings. */
export function businessFields() {
  const now = S.crm.business;
  const name = el("input", { type: "text", value: now?.name ?? "", maxLength: 120, autocomplete: "organization" });
  const kind = el("select", {}, ...S.crm.templates.map(x => el("option", { value: x.id, selected: x.id === now?.template }, x.name)));
  // At the first start, the money of the country this computer is set to.
  const usual = now?.currency ?? { IN: "INR", GB: "GBP" }[new Intl.Locale(navigator.language).region] ?? "USD";
  const currency = el("select", {}, ...S.crm.currencies.map(c => el("option", { value: c, selected: c === usual }, t(`currency.${c}`))));
  const stages = el("small", {});
  const paint = () => { const x = S.crm.templates.find(k => k.id === kind.value); stages.textContent = t("business.stages", { stages: [...x.stages, x.won].join(" → ") }); };
  kind.onchange = paint;
  paint();
  return {
    view: [el("label", { className: "field" }, el("span", {}, t("business.name")), name),
      el("label", { className: "field" }, el("span", {}, t("business.kind")), kind, stages),
      el("label", { className: "field" }, el("span", {}, t("business.currency")), currency)],
    save: () => quiet("set_business", { name: name.value, template: kind.value, currency: currency.value }),
    name,
  };
}

export const business = {
  render(main) {
    const f = businessFields(), out = el("p", { role: "status", className: "small bad" });
    const open = button(t("business.open"), ev => busy(ev.currentTarget, async () => {
      out.textContent = "";
      try { await f.save(); await start(); await go("begin"); } catch (e) { out.textContent = String(e); }
    }), { primary: true });
    f.name.onkeydown = ev => { if (ev.key === "Enter") open.click(); };
    main.append(page(t("business.title"), t("business.text"), ...f.view, open, out, el("p", { className: "quiet small" }, t("business.local"))));
    f.name.focus();
  },
};
