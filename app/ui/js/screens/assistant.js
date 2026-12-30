// The assistant chat. It works in the CRM with SwytchFlow's own tools and writes drafts; a person
// approves them under Approvals. Replies are plain text (textContent).
import { icon, el, button, quiet, dialog, busy, listen } from "../ui.js";
import { S, load } from "../state.js";
import { go } from "../app.js";
import { counts } from "../frame.js";
import { AGENTS as NAMES, startHermes } from "../gateway.js";
import { liveTrace, savedTrace } from "../trace.js";
import { flow } from "../flow.js";
import { usageMeter } from "../usage.js";
import { t, plural } from "../strings.js";

// One conversation per assistant. It keeps running while another screen is open.
// Each mounted view registers a painter; any change repaints every view that is still attached.
const C = { key: null, turn: 0 };
// The draft stays in this window only. Never put unsent customer text in browser storage.
let pendingText = "";
export function leaveFocus() {
  document.querySelector("#app")?.classList.remove("agent-view", "agent-panel");
}
const painters = new Set();
const paintAll = () => { for (const p of [...painters]) p(); };
// While a reply is pending, every status line shows how long it has been waiting.
const statuses = new Set();
const waited = () => C.busy && C.since ? ` ${Math.round((Date.now() - C.since) / 1000)} s` : "";
const statusLine = () => C.status + waited();
const tick = () => { for (const s of [...statuses]) s.isConnected ? (s.firstChild ? s.firstChild.textContent = statusLine() : null) : statuses.delete(s); };
setInterval(() => { if (!C.busy) return; tick(); if (C.live?.trace.some(s => s.status === "running")) paintAll(); }, 1000);
function useChat(key) {
  if (C.key === key) return;
  pendingText = "";
  Object.assign(C, { key, chatId: null, chats: [], query: "", renaming: null, loaded: false, history: [], limited: false, status: "", busy: false });
  loadChat(null);
}

// While a reply streams in, the app sends what the assistant is doing: answer text, thinking
// (what the provider shares of it) and each tool step. Shown live, then kept with the reply.
const freshLive = () => ({ text: "", trace: [], note: "", view: liveTrace(workButton) });
let liveFrame = 0;
listen("chat-live", ({ payload: p }) => {
  if (!C.busy || !C.live || (C.chatId && p.chat !== C.chatId)) return;
  const L = C.live;
  if (p.kind === "text") L.text += p.text;
  else if (p.kind === "thinking") {
    if (L.trace.at(-1)?.kind === "thinking") L.trace.at(-1).text += p.text; else L.trace.push({ kind: "thinking", text: p.text });
  }
  else if (p.kind === "status") L.note = p.text;
  else if (p.kind === "tool") {
    let s = L.trace.findLast(x => x.id === p.id);
    if (!s) L.trace.push(s = { id: p.id, since: Date.now() });
    Object.assign(s, { kind: "tool", text: p.text, tool: p.tool, status: p.status, outcome: p.outcome, ms: p.ms });
    C.status = p.status === "running" ? `${p.text}…` : t("chat.waiting", { name: NAMES[S.assistant] });
  }
  if (!liveFrame) liveFrame = requestAnimationFrame(() => { liveFrame = 0; paintAll(); });
});

// The app says when the agent's local server comes up or goes away, so nothing polls for it.
const H = { state: null };
quiet("readiness").then(r => { H.state ??= r.agent; paintAll(); }).catch(() => {});
listen("agent-health", ({ payload }) => { H.state = payload; if (payload === "running" && C.offline) C.offline = false; paintAll(); });
/** Start Hermes from the chat and wait until it answers. */
async function startAgent(name) {
  C.status = t("agent.starting", { name }); paintAll();
  try { await startHermes(); C.offline = false; H.state = "running"; C.status = t("agent.started", { name }); }
  catch (e) { C.status = String(e); }
  paintAll();
}
// Where to see what a tool did.
const WORK_LINKS = [[/draft/, "approvals"], [/contact|note|search/, "contacts"], [/deal/, "deals"], [/task|overview/, "today"]];
const workButton = tool => {
  const [, screen] = (tool && WORK_LINKS.find(([re]) => re.test(tool))) || [];
  return screen ? el("button", { type: "button", className: "flat link", onclick: () => go(screen) }, t("chat.open", { place: t(`nav.${screen}`) })) : "";
};

// Chats are saved per Swytchcode account by the app. The window only shows them.
const asHistory = chat => (chat?.messages ?? []).map(m => [m.role, m.text, m.kind ?? null, m.tool ?? null, m.trace ?? null, m.took_ms ?? null]);
async function refreshChats() {
  const query = C.query || null;
  const list = await quiet("chat_list", { query }).catch(() => null);
  if (list && query === (C.query || null)) C.chats = list;
  paintAll();
}
/** Open a saved chat (null: the one open last). Ignored while a reply is pending. */
export async function loadChat(id) {
  if (C.busy) return;
  const key = C.key;
  const chat = await quiet("chat_open", { id }).catch(() => null);
  if (key !== C.key || C.busy) return;
  if (id != null && id !== C.chatId) pendingText = "";
  Object.assign(C, { listing: false, chatId: chat?.id ?? null, history: asHistory(chat), loaded: true, limited: false, offline: false, status: "" });
  await refreshChats();
}
/** Is an answer still on its way? */
export const chatBusy = () => !!C.busy;
export function newChat() {
  if (C.busy) return;
  pendingText = "";
  Object.assign(C, { listing: false, chatId: null, history: [], limited: false, offline: false, status: "" });
  paintAll();
}
/** Something the app said or did in this chat. work=true puts it on the chat's timeline. */
function note(text, work = false) {
  C.history.push(["assistant", text, work ? "work" : null]);
  const key = C.key;
  // Notes are saved in order, and a new chat gets its id before the next message is sent.
  C.saving = (C.saving ?? Promise.resolve()).then(() => quiet("chat_note", { id: C.chatId, agent: S.assistant, text, work }))
    .then(id => { if (key === C.key) { C.chatId = id; refreshChats(); } })
    .catch(() => { C.status = t("chat.unsaved"); paintAll(); });
}

/** Thread and composer for the current assistant, appended to host. In the side panel it has no side of its own. */
export function mountChat(host, panel = false) {
  useChat(S.assistant);
  const name = NAMES[S.assistant];
  const agentic = S.assistant === "hermes";
  const thread = el("div", { className: "thread", role: "log", ariaLive: "polite" });
  const ask = el("textarea", { maxLength: 4000, rows: 1, disabled: !name, ariaLabel: t("chat.box") });
  ask.value = pendingText;
  ask.oninput = () => { pendingText = ask.value; };
  const status = el("p", { role: "status", className: "small quiet row" }, el("span", {}),
    button(t("chat.stop"), () => {
      // Closes the stream, which ends the assistant's run. A step that already ran stays done.
      quiet("chat_stop").catch(() => {});
      const trace = C.live?.trace.map(s => s.status === "running" ? { ...s, status: "failed", ms: Date.now() - s.since } : s), ms = Date.now() - C.since;
      C.turn++; C.busy = false; C.since = 0; C.live = null;
      note(t("chat.stoppedReply"));
      C.history.at(-1).splice(3, 3, null, trace, ms);
      C.status = ""; paintAll(); ask.focus();
    }));
  statuses.add(status);
  // Agent health: one dot above the message box, from the app's own check.
  const health = el("p", { className: "health small" });
  const paintHealth = () => {
    const st = H.state;
    health.hidden = C.busy || !name || !st || st === "off";
    if (health.hidden) return;
    health.dataset.state = st;
    health.replaceChildren(el("span", { className: "dot", ariaHidden: "true" }),
      el("span", {}, t(st === "running" ? "chat.ready" : "chat.stopped", { name })),
      st === "stopped" && S.assistant === "hermes" ? el("button", { type: "button", className: "flat link", onclick: ev => busy(ev.currentTarget, () => startAgent(name)) }, t("chat.start")) : "");
  };
  // The side of the page shows who is speaking; a screen reader hears it.
  const say = (text, trace, ms) => el("div", { className: "msg" }, el("span", { className: "sr" }, name), savedTrace(trace, ms, workButton), el("p", {}, text));
  /** A card in the conversation: title, content, then its buttons in a row of their own. */
  const card = (label, ...kids) => el("div", { className: "box card" }, el("h2", {}, label), ...kids);

  // Title and state of the open chat.
  const title = panel ? el("h3", {}) : el("h1", { id: "screen-title" }), state = el("span", { className: "quiet small" });
  const chatsButton = button(t("chat.chats"), () => { C.listing = !C.listing; paintAll(); if (C.listing) search.focus(); }, { flat: true, ico: "history" });
  const view = button(t(agentic ? "view.agentic" : "view.focus"), () => {
    const app = document.getElementById("app");
    const full = !app.classList.contains("agent-view");
    app.classList.toggle("agent-view", full);
    app.classList.toggle("agent-panel", full && panel);
    view.setAttribute("aria-pressed", String(full));
    view.replaceChildren(icon(full ? "manualDesk" : "focusChat", 18), t(full ? "view.manual" : agentic ? "view.agentic" : "view.focus"));
    if (!C.listing && !ask.disabled) ask.focus({ preventScroll: true });
  }, { flat: true, ico: "focusChat" });
  view.classList.add("viewtoggle");
  view.setAttribute("aria-pressed", "false");
  const top = el("header", { className: "chattop" }, title, state, el("div", { className: "actions" }, name ? view : null, chatsButton));
  const chatState = () => {
    if (C.limited) return t("chat.stateLimit");
    if (C.offline) return t("chat.stateOffline");
    if (C.busy) return t("chat.stateBusy");
    return "";
  };
  const paintTop = () => {
    title.textContent = C.listing ? t("chat.chats") : C.chats.find(c => c.id === C.chatId)?.title ?? t("chat.new");
    state.textContent = C.listing ? "" : chatState();
    chatsButton.setAttribute("aria-pressed", String(!!C.listing));
    side.hidden = !C.listing;
    for (const part of [thread, composer]) part.hidden = !!C.listing;
    if (ask.value !== pendingText) ask.value = pendingText;
    ask.placeholder = !name ? "" : t(C.history.length ? "chat.hintReply" : "chat.hintNew");
  };
  // Follow new text only when the end is in view: reading further up is never interrupted. A new
  // message, chat or question for the person always comes into view.
  let seen = "";
  const paint = () => {
    const at = thread.scrollTop, had = thread.contains(document.activeElement) ? document.activeElement : null;
    const now = JSON.stringify([C.chatId, C.turn, C.loaded, C.limited, C.offline]);
    const follow = seen !== now || thread.scrollHeight - at - thread.clientHeight < 60;
    seen = now;
    thread.replaceChildren();
    paintTop();
    paintHealth();
    status.firstChild.textContent = statusLine();
    status.lastChild.hidden = !C.busy;
    status.hidden = !C.busy && !C.status;
    sendButton.hidden = C.busy;
    ask.disabled = !name || C.busy;
    if (!name) {
      thread.append(el("p", {}, t("chat.noAgent")), button(t("chat.setUp"), () => go("settings", { tab: "agent" })));
      return;
    }
    const fresh = C.loaded && !C.history.length;
    thread.classList.toggle("fresh", fresh);
    if (fresh) thread.append(el("div", { className: "starters" },
      el("h2", {}, t("chat.what")), el("p", { className: "quiet" }, t(agentic ? "chat.nothing" : "chat.talkOnly")),
      el("ul", {}, ...(agentic ? [["today", "today"], ["lead", "lead"], ["follow", "email"], ["quiet", "clock"]] : [["words", "chat"]]).map(([k, ico]) =>
        el("li", {}, button(t(`starter.${k}`), () => { pendingText = ask.value = t(`starter.${k}Ask`); ask.focus(); }, { flat: true, ico }))))));
    if (!C.loaded) thread.append(el("p", { className: "quiet small" }, t("chat.opening")));
    // The steps of a reply are listed in its trace, so their own lines would say it twice.
    const traced = i => { while (C.history[i]?.[2] === "work" && C.history[i][3]) i++; return C.history[i]?.[4]?.length; };
    for (const [i, [w, text, kind, tool, trace, ms]] of C.history.entries()) if (!(kind === "work" && tool && traced(i))) thread.append(
      kind === "work" ? el("p", { className: "work small" }, el("span", {}, text), workButton(tool))
        : w === "user" ? el("div", { className: "msg you" }, el("span", { className: "sr" }, t("chat.you")), el("p", {}, text)) : say(text, trace, ms));
    if (C.busy && C.live) {
      const L = C.live;
      L.view.update(L.trace);
      thread.append(el("div", { className: "msg live", ariaBusy: "true" }, el("span", { className: "sr" }, name),
        L.view.box,
        L.text ? el("p", {}, L.text) : !L.trace.length ? el("p", { className: "quiet" }, L.note || t("chat.working", { name })) : ""));
    }
    if (C.limited) {
      thread.append(card(t("chat.limit"),
        el("p", {}, t("chat.limitText")),
        el("div", { className: "actions" }, button(t("agent.settings"), () => go("settings", { tab: "agent" })))));
    }
    if (C.offline) {
      const start = button(t("chat.startName", { name }), ev => busy(ev.currentTarget, () => startAgent(name)), { primary: true, disabled: S.assistant !== "hermes" });
      thread.append(card(t("chat.stopped", { name }),
        el("p", {}, t("chat.notSent")),
        el("div", { className: "actions" }, start, button(t("agent.settings"), () => go("settings", { tab: "agent" }), { flat: true }))));
    }
    // Drafts are decided on their own page, where the whole message can be read.
    const waiting = S.crm.waiting.length;
    if (waiting && !C.busy && C.history.length) thread.append(card(plural("today.waiting", waiting), el("p", { className: "quiet" }, t("chat.draftsText")),
      el("div", { className: "actions" }, button(t("today.look"), () => go("approvals"), { primary: true }))));
    thread.scrollTop = follow ? thread.scrollHeight : at;
    if (had?.isConnected && document.activeElement !== had) had.focus({ preventScroll: true });
  };

  const send = async () => {
    const text = ask.value.trim();
    if (!text || !name || ask.disabled) return;
    const key = C.key, turn = ++C.turn;
    C.since = Date.now();
    C.limited = false;
    C.offline = false;
    C.live = freshLive();
    C.busy = true;
    pendingText = ask.value = "";
    const mine = C.history.push(["user", text]) - 1;
    C.status = t("chat.waiting", { name });
    paintAll();
    const done = () => { if (turn !== C.turn) return; C.busy = false; C.since = 0; C.live = null; paintAll(); };
    try {
      const which = S.assistant;
      await C.saving;
      const turnResult = await quiet("agent_chat", { which, chat: C.chatId, text, agentic });
      if (key !== C.key || which !== S.assistant || turn !== C.turn) return;
      C.chatId = turnResult.chat;
      if (turnResult.keys_removed) {
        // Show what was really saved and sent: the message with the key taken out.
        const saved = await quiet("chat_open", { id: C.chatId }).catch(() => null);
        const sent = saved?.messages.filter(m => m.role === "user").pop()?.text;
        if (C.history[mine]?.[0] === "user") C.history[mine][1] = sent ?? t("chat.keyRemoved");
        note(t("chat.keyTaken"), true);
      }
      C.history.push(["assistant", turnResult.reply.trim(), null, null, turnResult.trace, turnResult.took_ms]);
      await load().then(counts).catch(() => {});  // it may have changed records or written a draft
      refreshChats();
      C.status = "";
    } catch (e) {
      if (turn !== C.turn) return;
      C.history.pop();
      pendingText = ask.value = text;
      const why = String(e);
      C.limited = why.includes("usage limit");
      C.offline = why.includes("assistant offline");
      C.status = C.limited || C.offline ? "" : why.includes("assistant timed out") ? t("chat.timedOut", { name })
        : why.includes("key refused") || why.includes("API key first") ? t("chat.keyRefused", { name })
        : t("chat.failedSend");
    }
    done();
  };
  ask.onkeydown = ev => { if (ev.key === "Enter" && !ev.shiftKey) { ev.preventDefault(); send(); } };

  // Saved chats, newest first, each with the last thing done in it. They take the place of the conversation.
  const side = el("section", { className: "chats", ariaLabel: t("chat.saved") });
  const when = iso => { const d = new Date(iso); return isNaN(d) ? "" : d.toDateString() === new Date().toDateString() ? d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : d.toLocaleDateString([], { day: "numeric", month: "short" }); };
  const removeChat = c => {
    const d = dialog({ title: t("chat.remove"), body: [
      el("p", {}, el("strong", {}, c.title)),
      el("p", { className: "quiet small" }, t("chat.removeText")),
    ], actions: [button(t("chat.removeYes"), async () => {
      d.close();
      try { await quiet("chat_delete", { id: c.id }); if (c.id === C.chatId) newChat(); await refreshChats(); }
      catch { C.status = t("chat.removeFailed"); paintAll(); }
    }), button(t("chat.keep"), () => d.close(), { primary: true })] });
  };
  const search = el("input", { type: "search", placeholder: t("chat.search"), ariaLabel: t("chat.search"), autocomplete: "off", spellcheck: false, value: C.query ?? "" });
  let searchTimer;
  search.oninput = () => { clearTimeout(searchTimer); searchTimer = setTimeout(() => { C.query = search.value.trim(); refreshChats(); }, 200); };
  const rename = async (c, title) => {
    C.renaming = null;
    if (title.trim() && title.trim() !== c.title) {
      try { await quiet("chat_rename", { id: c.id, title }); }
      catch { C.status = t("chat.titleRule"); }
    }
    await refreshChats();
  };
  const row = c => {
    const current = c.id === C.chatId;
    if (C.renaming === c.id) {
      const input = el("input", { type: "text", value: c.title, maxLength: 80, ariaLabel: t("chat.title") });
      input.onkeydown = ev => { if (ev.key === "Enter") { ev.preventDefault(); rename(c, input.value); } else if (ev.key === "Escape") { ev.preventDefault(); C.renaming = null; paintAll(); } };
      input.onblur = () => { if (C.renaming === c.id) rename(c, input.value); };
      queueMicrotask(() => { input.focus(); input.select(); });
      return el("li", { className: "current renaming" }, input);
    }
    return el("li", { className: current ? "current" : "" },
      el("button", { type: "button", className: "flat open", ariaCurrent: current ? "true" : null, disabled: C.busy, onclick: () => loadChat(c.id), title: c.title },
        el("span", { className: "title" }, c.title),
        el("small", {}, c.last_work || (c.messages ? plural("chat.messages", c.messages) : "")), el("small", { className: "when" }, when(c.updated))),
      el("span", { className: "rowacts" },
        el("button", { type: "button", className: "flat", ariaLabel: t("chat.renameName", { title: c.title }), title: t("chat.rename"), disabled: C.busy, onclick: () => { C.renaming = c.id; paintAll(); } }, icon("edit", 14)),
        el("button", { type: "button", className: "flat", ariaLabel: t("chat.removeName", { title: c.title }), title: t("chat.removeHere"), disabled: C.busy, onclick: () => removeChat(c) }, icon("close", 14))));
  };
  const list = el("ul", {});
  const empty = el("p", { className: "quiet small" });
  const create = button(t("chat.new"), () => { newChat(); ask.focus(); }, { primary: true });
  side.append(el("div", { className: "chatshead" }, search, create), list, empty);
  const paintSide = () => {
    create.disabled = C.busy;
    // Don't repaint the list under an open rename box (it would lose what is typed).
    if (C.renaming && list.querySelector(".renaming")) return;
    list.replaceChildren(...C.chats.map(row));
    empty.hidden = !!C.chats.length;
    empty.textContent = C.query ? t("chat.noMatch") : t("chat.empty");
  };
  const sendButton = button(t("chat.send"), () => send(), { disabled: !name, primary: true, ico: "send" });
  const model = button(name ?? t("setup.agent"), () => go("settings", { tab: "agent" }), { flat: true, ico: "computeUnit", title: t("view.configure") });
  model.classList.add("enginepick");
  const composer = el("div", { className: "composer" }, ask, el("div", { className: "composerfoot" }, health, status, el("div", { className: "actions" }, name ? model : null, usageMeter(true), sendButton)));
  if (name) composer.prepend(el("div", { className: "agent-scope small quiet" },
    icon(agentic ? "workspaceLink" : "lock", 15), t(agentic ? "view.scope" : "view.talk")));
  host.classList.add("chat");
  if (panel) host.classList.add("panelchat");
  const rail = el("aside", { className: "rail", ariaLabel: t("flow.title") }, el("h2", {}, t("flow.title")));
  // Drawn again when a draft arrives, a run ends or the assistant starts or stops.
  let drawn = null;
  const paintRail = () => {
    if (panel) return;
    const now = [S.crm.waiting.length, H.state, C.busy].join();
    if (now === drawn) return;
    drawn = now;
    flow({ upright: true }).then(f => { if (drawn === now) rail.replaceChildren(rail.firstChild, f, button(t("flow.apps"), () => go("apps"), { flat: true, ico: "apps" })); });
  };
  host.append(el("div", { className: "talk" }, top, thread, composer, side), panel ? "" : rail);
  const tracked = () => { if (!thread.isConnected) { painters.delete(tracked); return; } paint(); paintSide(); paintRail(); };
  painters.add(tracked);
  paint();
  paintSide();
  paintRail();
}

export default { render(main) { mountChat(main); } };
