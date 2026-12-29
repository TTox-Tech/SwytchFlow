// Contacts saved twice: find them, look at both, and make them one.
import { blank, button, confirm, dayName, el, face, icon, quiet, subhead } from "../ui.js";
import { fieldsOf } from "../state.js";
import { done, go } from "../app.js";
import { t } from "../strings.js";

/** Both contacts side by side. For each detail they differ in, the person picks one. */
export async function merge(ids) {
  // The one saved first stays, whichever was ticked first.
  const [a, b] = (await Promise.all(ids.map(id => quiet("contact_card", { id })))).sort((x, y) => x.contact.created.localeCompare(y.contact.created));
  const consent = c => c.consent.state === "given" ? [t("consent.given"), c.consent.source, dayName(c.consent.day)].filter(Boolean).join(", ") : "";
  const rows = [["name", t("contact.name"), c => c.contact.name], ["role", t("contact.role"), c => c.contact.role], ["company", t("contact.company"), c => c.company?.name], ["email", t("merge.email"), c => c.contact.email], ["phone", t("merge.phone"), c => c.contact.phone],
    ["source", t("contact.source"), c => c.contact.source], ["legal", t("contact.legal"), c => c.contact.legal && t(`contact.legal.${c.contact.legal}`)], ["consent", t("consent.title"), c => consent(c.contact)], ...fieldsOf("contact").map(f => [f.id, f.name, c => c.contact.fields[f.id]])]
    .map(([key, label, of]) => [key, label, of(a) || "", of(b) || ""]).filter(([, , x, y]) => x && y && x !== y);
  const taken = new Set();
  const choose = (key, value, second) => el("label", { className: "row option" }, el("input", { type: "radio", name: `merge-${key}`, checked: !second, onchange: () => { if (second) taken.add(key); else taken.delete(key); } }), el("span", {}, value));
  confirm({ title: t("merge.title"), roomy: true, yes: t("merge.yes"), note: t("merge.note"),
    text: [rows.length ? t("merge.text") : t("merge.same"), ...rows.map(([key, label, x, y]) => el("fieldset", { className: "pair" }, el("legend", {}, label), choose(key, x, false), choose(key, y, true)))],
    run: async () => { const c = await quiet("merge_contacts", { keep: a.contact.id, gone: b.contact.id, take: [...taken] }); await done({ id: c.id, same: false }, "contacts"); } });
}

export async function duplicates(main) {
  main.append(subhead(t("contact.title"), () => go("contacts"), t("same.title"), t("same.note")));
  const groups = await quiet("duplicates");
  if (!groups.length) return main.append(blank("check", t("same.none"), t("same.noneText")));
  main.append(...groups.map(g => el("section", { className: "alike" }, el("div", { className: "sectionhead" }, el("h2", {}, t(`same.${g.why}`)), button(t("same.compare"), () => merge(g.contacts.slice(0, 2).map(c => c.id)), { ico: "merge", title: t("same.compareOf", { name: g.contacts[0].name }) })),
    el("ul", { className: "rows" }, ...g.contacts.map(c => el("li", {}, face(c.name), el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("contacts", { id: c.id }) }, c.name),
      el("small", {}, [c.email, c.phone].filter(Boolean).join(", ") || t("same.nothing"))), el("small", {}, icon("clock", 14), " ", dayName(c.created.slice(0, 10)))))))));
}
