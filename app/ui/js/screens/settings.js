// Settings: a list of sections on the left, plain rows on the right. A row says what is set and has
// the buttons that change it.
import { el, button, chip, quiet, busy, head, line, lines, confirm, say, activity, connectionProblem } from "../ui.js";
import { S, setAssistant } from "../state.js";
import { AGENTS, askAgentKey, askGeminiKey, canStart, codeBox, installAgent, modelName, restartHermes, signInChatGPT, startHermes, stopHermes } from "../gateway.js";
import { chooseWorkspace } from "../workspace.js";
import { businessFields } from "./setup.js";
import { setupProblem } from "./signin.js";
import { go, refresh, showShortcuts } from "../app.js";
import { readUsage, usageOf, usageNote } from "../usage.js";
import { t } from "../strings.js";

const SECTIONS = ["business", "agent", "apps", "swytchcode", "data", "device"];
let section = "business", sub = null;  // sub: a page under a section

const again = () => go("settings", { focus: false });
const open = (name, page = null) => { section = name; sub = page; again(); };
/** Run an action behind a button. Its error stays on the page, above the rows. */
const act = (out, label, run, opts = {}) => button(label, ev => busy(ev.currentTarget, async () => {
  out.textContent = "";
  try { await run(); } catch (e) { out.textContent = e?.message ?? String(e); }
}), opts);
const text = (key, props = {}) => el("input", { type: "text", autocomplete: "off", spellcheck: false, ariaLabel: t(key), ...props });

export default {
  async render(main, opts = {}) {
    if (opts.tab) { section = SECTIONS.includes(opts.tab) ? opts.tab : section; sub = null; }
    else if (opts.focus !== false) sub = null;
    const list = el("nav", { className: "setnav", ariaLabel: t("settings.sections") }, ...SECTIONS.map(id =>
      el("button", { type: "button", className: "flat", ariaCurrent: id === section ? "page" : null, onclick: () => open(id) }, t(`settings.${id}`))));
    const out = el("p", { role: "status", className: "small bad" });
    const body = el("section", { className: "setbody", ariaLabelledby: "set-title" }, el("h2", { id: "set-title" }, t(sub ? `settings.${sub}` : `settings.${section}`)),
      sub ? el("div", {}, el("button", { type: "button", className: "link quiet", onclick: () => open(section) }, t("settings.back", { name: t(`settings.${section}`) }))) : null, out);
    main.append(head(t("nav.settings")), el("div", { className: "settings" }, list, body));
    const view = await (sub === "log" ? appLog(out) : PAGES[section](out));
    if (body.isConnected) body.append(...[].concat(view));
    if (sub === "log") body.querySelector("#activity").onactivity();
  },
};

const PAGES = { business, agent, apps, swytchcode, data, device };

function business() {
  const b = S.crm.business, kind = S.crm.templates.find(x => x.id === b.template);
  const edit = () => {
    const f = businessFields();
    confirm({ title: t("business.change"), text: f.view, note: t("business.changeNote"), yes: t("page.save"), run: async () => { await f.save(); await refresh(); } });
    f.name.focus();
  };
  return lines(
    line(t("business.name"), b.name, null, button(t("settings.change"), edit)),
    line(t("business.kind"), kind?.name ?? "", t("business.stages", { stages: b.stages.filter(s => s.outcome !== "lost").map(s => s.name).join(" → ") })),
    line(t("business.currency"), t(`currency.${b.currency}`), t("business.currencyNote")));
}

/** What can be connected, and what can't yet. Nothing here pretends to work. */
function apps() {
  return [el("p", { className: "quiet" }, t("apps.text")), lines(...["gmail", "calendar", "slack", "stripe", "razorpay", "whatsapp"].map(a => line(t(`apps.${a}`), chip("quiet", t("apps.notYet")), t(`apps.${a}Text`))))];
}

async function swytchcode(out) {
  const [d, info, spent] = await Promise.all([quiet("doctor").catch(() => S.doctor ?? {}), quiet("settings_info").catch(() => null), readUsage()]);
  S.doctor = d;
  const signOut = () => confirm({ title: t("setup.outTitle"), text: t("setup.outText", { who: d.session ?? t("setup.thisAccount") }), yes: t("setup.out"), run: async () => {
    await quiet("swytchcode_logout");
    S.doctor = await quiet("doctor").catch(() => ({ ...d, session: null }));
    again();
  } });
  const addKey = () => {
    const key = text("setup.key", { type: "password", id: "sc-key" });
    confirm({ title: t("setup.keyTitle"), text: [t("setup.keyText"), key, d.session ? el("p", { className: "small" }, t("settings.keyReplaces", { who: d.session })) : null], note: t("setup.keySaved"), yes: t("agent.saveKey"), run: async () => {
      const token = key.value.trim();
      if (!token) throw t("setup.keyEmpty");
      key.value = "";
      try { await quiet("setup", { token, workspaceName: null }); } catch (e) { throw String(e).startsWith("Policy pack differs.") ? t("settings.packDiffers") : setupProblem(e); }
      again();
    } });
    key.focus();
  };
  const forgetKey = () => confirm({ title: t("settings.keyForget"), text: t("settings.keyForgetText"), yes: t("settings.forget"), run: async () => {
    await quiet("clear_token");
    S.doctor = await quiet("doctor").catch(() => ({ ...d, token: false }));
    again();
  } });
  return lines(
    line(t("settings.account"), d.token || d.environment ? t("settings.withKey") : d.session ?? t("settings.signedOut"),
      // swy uses a key before the browser sign-in, so the line names what is really in use.
      !d.session ? null : d.token ? t("settings.keyWins", { who: d.session }) : d.environment ? null : t("settings.withBrowser"),
      d.session && d.token ? button(t("settings.chooseSignIn"), () => go("signin"))
        : d.session ? button(t("setup.out"), signOut)
        : d.environment ? null : button(t("setup.browser"), () => go("signin", { browser: d.token }))),
    line(t("setup.key"), t(d.token ? "settings.saved" : d.environment ? "settings.keyEnv" : "settings.keyNone"), t("settings.keyNote"),
      button(t(d.token ? "settings.replace" : "settings.add"), addKey), d.token ? button(t("settings.forget"), forgetKey) : null),
    line(t("settings.workspace"), d.workspace || t("settings.workspaceDefault"), t("settings.workspaceHint"), button(t("settings.change"), ev => busy(ev.currentTarget, async () => {
      out.textContent = "";
      try { await chooseWorkspace(again); } catch (e) { out.textContent = connectionProblem(e); }
    }))),
    line(t("settings.usage"), spent ? usageOf(spent) : t("settings.unknown"), spent ? usageNote(spent) : null));
}

const statusOf = async which => {
  if (which === "hermes") return quiet("hermes_status").catch(() => null);
  const [cli, running] = await Promise.all([quiet("assistant_cli", { which }).catch(() => [false]), quiet("agent_port_open", { which }).catch(() => false)]);
  return { installed: cli[0], running };
};
const runs = (h, name) => !h ? chip("quiet", t("agent.unknown", { name })) : !h.installed ? chip("quiet", t("agent.notInstalled")) : h.running ? chip("ok", t("agent.running")) : chip("quiet", t("agent.stopped"));

/** The assistant's own program: choose it, start it, its model, its key and its limits. */
async function agent(out) {
  const which = S.assistant, name = AGENTS[which];
  const pick = el("select", { ariaLabel: t("setup.agent"), onchange: async () => {
    try { await setAssistant(pick.value); } catch (e) { out.textContent = String(e); return; }
    again();
  } }, ...["none", ...Object.keys(AGENTS)].map(v => el("option", { value: v, selected: v === which }, AGENTS[v] ?? t("agent.none"))));
  const chosen = line(t("setup.agent"), pick, t(which === "hermes" ? "agent.hermesNote" : which === "openclaw" ? "agent.openclawNote" : "agent.noneNote"));
  if (!name) return lines(chosen);
  const own = which === "hermes";
  const [h, key] = await Promise.all([statusOf(which), quiet("agent_key_status", { which }).catch(() => null)]);
  const redo = (label, run, opts) => act(out, label, async () => { await run(); again(); }, opts);
  const forget = (title, words, command, args) => button(t("settings.forget"), () => confirm({ title, text: words, yes: t("settings.forget"), run: async () => { await quiet(command, args); again(); } }));
  // A running Hermes reads its model and key when it starts.
  const fresh = async () => { if (own && h?.running) await restartHermes(); again(); };
  const install = () => { say(t("agent.installing")); return installAgent(which); };
  const box = h?.sandbox;
  return lines(chosen,
    line(t("agent.program"), runs(h, name), own ? null : t("agent.ownProgram"), !h || h.installed ? null : redo(t("agent.install", { name }), install),
      own && h?.running ? redo(t("agent.stop"), stopHermes) : null, own && h?.installed && !h.running ? redo(t("agent.start"), startHermes, { disabled: !canStart(h) }) : null),
    own ? line(t("agent.model"), modelName(h), t("agent.modelNote")) : null,
    own ? line(t("agent.chatgpt"), el("div", { className: "field" }, t(h?.signed_in === "hermes" ? "agent.chatgptOwn" : h?.signed_in ? "agent.chatgptOn" : "agent.chatgptOff"), codeBox()), t("agent.chatgptNote"),
      h?.installed ? redo(t(h.signed_in ? "agent.chatgptAgain" : "agent.chatgptSignIn"), signInChatGPT) : null) : null,
    own ? line(t("agent.gemini"), t(h?.gemini ? "settings.saved" : "agent.notSaved"), t("agent.geminiNote"), button(t(h?.gemini ? "settings.replace" : "settings.add"), () => askGeminiKey(fresh)),
      h?.gemini ? forget(t("agent.geminiForget"), t("agent.geminiForgetText"), "forget_gemini_key") : null) : null,
    line(t("agent.connection"), h?.running ? chip("ok", t("agent.answers")) : chip("quiet", t("agent.silent")), t("agent.testNote"),
      act(out, t("agent.test"), async () => { try { await quiet("test_agent", { which }); } catch { throw t("agent.testFailed"); } say(t("agent.testOk")); }, { disabled: !key || !h?.running })),
    line(t("agent.key"), t(key ? "settings.saved" : "agent.notSaved"), t(own ? "agent.keyOwn" : "agent.keyText"), button(t(key ? "settings.replace" : "settings.add"), () => askAgentKey(which, again)),
      key ? forget(t("agent.keyForget", { name }), t("agent.keyForgetText"), "forget_agent_key", { which }) : null),
    line(t("agent.can"), t(own ? "agent.canText" : "agent.canLess"), t(own ? "agent.cannot" : "agent.cannotLess")),
    own ? line(t("agent.sees"), t("agent.seesText"), t("agent.seesNote")) : null,
    own && h?.running ? line(t("agent.limits"), box?.state === "sandboxed" ? chip("ok", t("agent.limitsOk")) : chip("pending", t("agent.limitsOpen", { why: box?.why ?? t("agent.notStartedHere") })), t("agent.limitsNote")) : null);
}

async function data() {
  const info = await quiet("settings_info").catch(() => null);
  return lines(
    line(t("data.records"), t("data.recordsText"), el("code", {}, info?.data_dir ?? t("settings.unknown"))),
    line(t("data.encryption"), t("data.encryptionText")),
    line(t("data.secrets"), t("data.secretsText"), t("data.secretsNote")),
    line(t("data.outside"), t("data.outsideText"), t("data.outsideNote")),
    line(t("data.history"), t("data.historyText")));
}

/** Look for a newer version. It is installed only from the dialog. */
async function checkUpdates(out) {
  out.textContent = "";
  let found;
  try { found = await quiet("update_check"); } catch { out.textContent = t("update.failed"); return; }
  if (!found) { out.textContent = t("update.none"); return; }
  confirm({
    title: t("update.ready", { v: found.version }), yes: t("update.install"), no: t("update.later"),
    text: found.notes.length ? el("ul", {}, ...found.notes.map(x => el("li", {}, x))) : [], note: t("update.how"),
    run: async state => {
      state.textContent = "";
      say(t("update.loading"));
      try { await quiet("update_install"); } catch { throw t("update.notInstalled"); }
    },
  });
}

async function device() {
  const [d, info, updates] = await Promise.all([quiet("doctor").catch(() => S.doctor ?? {}), quiet("settings_info").catch(() => null), quiet("updates_offered").catch(() => false)]);
  const found = el("span", { role: "status" });
  S.doctor = d;
  const look = el("select", { ariaLabel: t("device.theme"), onchange: () => window.theme.set(look.value) },
    ...["system", "light", "dark"].map(v => el("option", { value: v, selected: v === window.theme.get() }, t(`theme.${v}`))));
  return lines(
    line(t("device.theme"), look),
    line(t("device.version"), t("device.versionText", { v: info?.version ?? "" }), el("span", {}, d.runtime ?? "", el("br"), el("code", {}, d.cli || t("device.noCli")), updates ? el("br") : "", found), updates ? button(t("update.check"), ev => busy(ev.currentTarget, () => checkUpdates(found))) : ""),
    line(t("device.motion"), t("device.motionText")),
    line(t("device.keyboard"), t("shortcuts.title"), null, button(t("device.view"), showShortcuts)),
    line(t("device.diagnostics"), t("device.diagnosticsText"), t("device.diagnosticsNote"), button(t("device.view"), () => open("device", "log"))));
}

/** What the window asked the app to do since it opened. Operation names and counts only. */
function appLog(out) {
  const stream = el("div", { id: "activity", role: "log", ariaLabel: t("settings.log"), tabIndex: 0 });
  stream.onactivity = () => stream.replaceChildren(...activity.slice().reverse().map(([time, operation, outcome]) =>
    el("div", {}, el("time", {}, time), el("span", {}, operation), el("span", { className: outcome === "Failed" ? "bad" : "quiet" }, outcome))));
  return [el("div", { className: "sectionhead" }, el("p", { className: "quiet small" }, t("device.logText")), act(out, t("device.export"), async () => {
    try { say(t("device.exported", { path: await quiet("export_diagnostics") })); } catch { throw t("device.exportFailed"); }
  })), stream];
}
