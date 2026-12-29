// Approvals: every message and meeting waits here until a person has read it. What is shown is what
// goes out: Approve sends back the hash of the draft on this card, and the app refuses any other.
import { blank, el, icon, button, busy, chip, confirm, form, head, quiet, say, when } from "../ui.js";
import { S } from "../state.js";
import { go, refresh } from "../app.js";
import { t, plural } from "../strings.js";

const STATE = { waiting: "pending", expired: "quiet", sending: "pending", sent: "ok", failed: "bad", unknown: "bad", rejected: "quiet" };
const kindIcon = d => d.action.kind === "email" ? "email" : "meeting";
let picked = null;  // the draft that is open on the right
let opened = false;  // where there is no room for both, is the draft or the list showing?
const title = d => d.action.kind === "email" ? d.action.subject : d.action.title;

/** The time of a meeting, in its own time zone and not this computer's. */
function meetingTime(a) {
  const [day, clock = ""] = a.starts.split("T"), zone = clock.slice(8) || clock.slice(5);
  return `${new Date(`${day}T00:00`).toLocaleDateString([], { weekday: "short", day: "numeric", month: "short", year: "numeric" })}, ${clock.slice(0, 5)} (UTC${zone === "Z" ? "+00:00" : zone})`;
}

/** One line for a draft, on a contact's page and in the list of finished ones. */
export const draftRow = d => el("li", {}, icon(kindIcon(d), 18), el("div", { className: "grow" }, el("button", { type: "button", className: "link rowname", onclick: () => go("approvals", { id: d.id }) }, title(d)),
  el("small", {}, [d.contact, when(d.updated)].filter(Boolean).join(", "))), chip(STATE[d.state], t(`draft.${d.state}`)));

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

/** The whole draft, as it would go out, with the decision under it. */
function reader(d) {
  const a = d.action, email = a.kind === "email";
  const out = el("p", { role: "status", className: "small bad" });
  const row = (label, value) => el("div", {}, el("dt", {}, label), el("dd", {}, value));
  const act = (label, run, opts) => button(label, ev => busy(ev.currentTarget, async () => {
    out.textContent = "";
    try { await run(); } catch (e) { out.textContent = String(e); }
  }), opts);
  const settle = wentOut => async () => { await quiet("settle_draft", { id: d.id, wentOut }); await refresh(); };
  return el("section", { className: "card reader", ariaLabel: title(d) },
    el("div", { className: "cardhead" }, el("span", { className: "kind" }, icon(kindIcon(d), 18), t(`draft.kind.${a.kind}`)), chip(STATE[d.state], d.state === "waiting" ? t(`draft.from.${d.by}`) : t(`draft.${d.state}`))),
    el("h2", {}, title(d)),
    el("dl", {}, row(t("draft.to"), [d.contact, `<${email ? a.to : a.with}>`].filter(Boolean).join(" ")),
      email ? "" : row(t("draft.when"), meetingTime(a)), email ? "" : row(t("draft.length"), plural("draft.min", a.minutes)), d.deal ? row(t("draft.about"), d.deal) : ""),
    email ? el("p", { className: "letter" }, a.body) : null,
    d.state === "unknown" ? el("p", { className: "warn" }, t(email ? "draft.unknownText" : "draft.unknownMeeting")) : null,
    d.state === "expired" ? el("p", { className: "warn" }, t("draft.expiredText")) : null,
    out,
    d.state === "waiting" ? el("p", { className: "small quiet promise" }, icon("lock", 16), t(email ? "draft.promise" : "draft.promiseMeeting", { to: email ? a.to : a.with })) : null,
    d.state === "waiting" ? el("div", { className: "actions" },
      act(t(email ? "draft.approve" : "draft.approveMeeting"), async () => { await quiet("approve_draft", { id: d.id, seen: d.hash }); say(t("draft.went")); await refresh(); }, { primary: true }),
      button(t("draft.edit"), () => edit(d)), act(t("draft.reject"), async () => { await quiet("reject_draft", { id: d.id }); picked = null; opened = false; await refresh(); }, { flat: true }))
      : d.state === "expired" ? el("div", { className: "actions" }, act(t("draft.renew"), async () => { await quiet("renew_draft", { id: d.id }); await refresh(); }, { primary: true }),
        act(t("draft.reject"), async () => { await quiet("reject_draft", { id: d.id }); await refresh(); }, { flat: true }))
      : d.state === "unknown" ? el("div", { className: "actions" }, act(t("draft.itWent"), settle(true)),
        button(t("draft.itDidNot"), () => confirm({ title: t("draft.sureTitle"), text: t("draft.sureText"), yes: t("draft.itDidNot"), run: settle(false) }))) : null);
}

export default {
  async render(main, opts = {}) {
    const waiting = S.crm.waiting, past = await quiet("past_drafts");
    const review = el("div", { className: "review" });
    if (opts.id) { picked = opts.id; opened = true; delete opts.id; }  // a link opens its draft once; after that the person chooses
    main.append(head(t("nav.approvals"), t("draft.rule")));
    if (!waiting.length && !past.length) {
      main.append(blank("approvals", t("draft.none"), t("draft.noneText")));
      return;
    }
    const list = el("div", { className: "queue" }), view = el("div", { className: "opened" });
    const item = d => el("li", {}, el("button", { type: "button", className: "queued", ariaCurrent: d.id === picked ? "true" : null, onclick: () => { picked = d.id; review.classList.add("one"); paint(); list.querySelector("[aria-current]")?.focus(); } },
      icon(kindIcon(d), 20), el("span", { className: "grow" }, el("strong", {}, title(d)), el("small", {}, [d.contact, when(d.updated)].filter(Boolean).join(", "))),
      d.state === "waiting" ? el("small", {}, t(`by.${d.by}`)) : chip(STATE[d.state], t(`draft.${d.state}`))));
    if (opened) review.classList.add("one");
    const paint = () => {
      opened = review.classList.contains("one");
      const all = [...waiting, ...past];
      if (!all.some(d => d.id === picked)) picked = waiting[0]?.id ?? null;
      const open = all.find(d => d.id === picked);
      list.replaceChildren(el("h2", {}, t("draft.waiting")), waiting.length ? el("ul", {}, ...waiting.map(item)) : el("p", { className: "quiet small" }, t("draft.none")),
        ...(past.length ? [el("h2", {}, t("draft.past")), el("ul", {}, ...past.map(item))] : []));
      view.replaceChildren(button(t("draft.back"), () => { opened = false; review.classList.remove("one"); }, { flat: true, ico: "back" }), open ? reader(open) : blank("approvals", t("draft.none"), t("draft.noneText")));
    };
    paint();
    review.append(list, view);
    main.append(review);
  },
};
