// Approvals: every message and meeting waits here until a person has read it. What is shown is what
// goes out: Approve sends back the hash of the draft on this card, and the app refuses any other.
import { el, button, busy, chip, confirm, form, head, quiet, say, when } from "../ui.js";
import { S, contactOf, dealOf, needsPerson } from "../state.js";
import { go, refresh } from "../app.js";
import { t, plural } from "../strings.js";

const STATE = { waiting: "pending", sending: "pending", sent: "ok", failed: "bad", unknown: "bad", rejected: "quiet" };
const title = d => d.action.kind === "email" ? d.action.subject : d.action.title;

/** The time of a meeting, in its own time zone and not this computer's. */
function meetingTime(a) {
  const [day, clock = ""] = a.starts.split("T"), zone = clock.slice(8) || clock.slice(5);
  return `${new Date(`${day}T00:00`).toLocaleDateString([], { weekday: "short", day: "numeric", month: "short", year: "numeric" })}, ${clock.slice(0, 5)} (UTC${zone === "Z" ? "+00:00" : zone})`;
}

/** One line for a draft, on a contact's page and in the list of finished ones. */
export const draftRow = d => el("li", {}, el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("approvals") }, title(d)),
  el("small", {}, [contactOf(d.contact_id)?.name, when(d.updated)].filter(Boolean).join(", "))), chip(STATE[d.state], t(`draft.${d.state}`)));

function edit(d) {
  const a = d.action, email = a.kind === "email";
  form({
    title: t("draft.edit"), yes: t("page.save"), note: t(email ? "draft.editNote" : "draft.editMeetingNote"),
    fields: email ? [{ key: "subject", label: t("draft.subject"), value: a.subject }, { key: "body", label: t("draft.body"), value: a.body, rows: 10 }]
      : [{ key: "title", label: t("draft.meeting"), value: a.title }, { key: "clock", label: t("draft.when"), type: "datetime-local", value: a.starts.slice(0, 16) }, { key: "minutes", label: t("draft.minutes"), type: "number", value: a.minutes }],
    save: async v => {
      const action = email ? { ...a, subject: v.subject, body: v.body } : { ...a, title: v.title, starts: `${v.clock}:00${a.starts.slice(19)}`, minutes: Number(v.minutes) };
      await quiet("edit_draft", { id: d.id, seen: d.hash, action });
      await refresh();
    },
  });
}

function card(d) {
  const a = d.action, email = a.kind === "email", who = contactOf(d.contact_id), deal = dealOf(d.deal_id);
  const out = el("p", { role: "status", className: "small bad" });
  const row = (label, value) => el("div", {}, el("dt", {}, label), el("dd", {}, value));
  const act = (label, run, opts) => button(label, ev => busy(ev.currentTarget, async () => {
    out.textContent = "";
    try { await run(); } catch (e) { out.textContent = String(e); }
  }), opts);
  const settle = wentOut => async () => { await quiet("settle_draft", { id: d.id, wentOut }); await refresh(); };
  return el("section", { className: "box card", ariaLabel: title(d) },
    el("div", { className: "cardhead" }, el("h2", {}, title(d)), chip(STATE[d.state], d.state === "waiting" ? t(`draft.from.${d.by}`) : t(`draft.${d.state}`))),
    el("dl", {}, row(t("draft.to"), [who?.name, `<${email ? a.to : a.with}>`].filter(Boolean).join(" ")),
      email ? "" : row(t("draft.when"), meetingTime(a)), email ? "" : row(t("draft.length"), plural("draft.min", a.minutes)), deal ? row(t("draft.about"), deal.title) : ""),
    email ? el("p", { className: "letter" }, a.body) : null,
    d.state === "unknown" ? el("p", { className: "warn" }, t(email ? "draft.unknownText" : "draft.unknownMeeting")) : null,
    out,
    d.state === "waiting" ? el("div", { className: "actions" },
      act(t(email ? "draft.approve" : "draft.approveMeeting"), async () => { await quiet("approve_draft", { id: d.id, seen: d.hash }); say(t("draft.went")); await refresh(); }, { primary: true }),
      button(t("draft.edit"), () => edit(d)), act(t("draft.reject"), async () => { await quiet("reject_draft", { id: d.id }); await refresh(); }, { flat: true }))
      : d.state === "unknown" ? el("div", { className: "actions" }, act(t("draft.itWent"), settle(true)),
        button(t("draft.itDidNot"), () => confirm({ title: t("draft.sureTitle"), text: t("draft.sureText"), yes: t("draft.itDidNot"), run: settle(false) }))) : null);
}

export default {
  render(main) {
    const waiting = S.crm.drafts.filter(needsPerson), past = S.crm.drafts.filter(d => !needsPerson(d)).slice(0, 30);
    main.append(head(t("nav.approvals"), t("draft.rule")));
    if (waiting.length) main.append(el("div", { className: "cards" }, ...waiting.map(card)));
    else main.append(el("div", { className: "box start" }, el("h2", {}, t("draft.none")), el("p", { className: "quiet" }, t("draft.noneText"))));
    if (past.length) main.append(el("section", { className: "past" }, el("h2", {}, t("draft.past")), el("ul", { className: "rows" }, ...past.map(draftRow))));
  },
};
