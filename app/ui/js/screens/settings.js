// Settings: a list of sections on the left, plain rows on the right. A row says what is set and has
// the buttons that change it.
import { icon, el, button, chip, toggle, quiet, busy, head, line, lines, confirm, form, say, activity, connectionProblem, packed } from "../ui.js";
import { S, fieldsOf, keep, setAssistant } from "../state.js";
import { AGENTS, askAgentKey, askGeminiKey, canStart, codeBox, installAgent, modelName, restartHermes, signInChatGPT, startHermes, stopHermes } from "../gateway.js";
import { chooseWorkspace } from "../workspace.js";
import { businessFields } from "./setup.js";
import { setupProblem } from "./signin.js";
import { go, refresh, showShortcuts } from "../app.js";
import { readUsage, usageOf, usageNote } from "../usage.js";
import { exportFile } from "./import.js";
import { t } from "../strings.js";

// Swytchcode Settings uses the official https://swytchcode.com/favicon/favicon-32x32.png stored locally.
const SYMBOLS = { business: "studioOffice", reminders: "alertTime", agent: "localAgent", data: "vaultDoor", device: "workstation" };
const SECTIONS = ["business", "reminders", "agent", "swytchcode", "data", "device"];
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
      el("button", { type: "button", className: "flat", ariaCurrent: id === section ? "page" : null, onclick: () => open(id) },
        id === "swytchcode" ? el("img", { src: "img/swytchcode.png", width: 19, height: 19, alt: "" }) : icon(SYMBOLS[id], 19),
        t(`settings.${id}`))));
    const out = el("p", { role: "status", className: "small bad" });
    const body = el("section", { className: "setbody", ariaLabelledby: "set-title" }, el("h2", { id: "set-title" }, t(sub ? `settings.${sub}` : `settings.${section}`)),
      sub ? el("div", {}, el("button", { type: "button", className: "link quiet", onclick: () => open(section) }, t("settings.back", { name: t(`settings.${section}`) }))) : null, out);
    main.append(head(t("nav.settings")), el("div", { className: "settings" }, list, body));
    const view = await (sub === "log" ? appLog(out) : PAGES[section](out));
    if (body.isConnected) body.append(...[].concat(view));
    if (sub === "log") body.querySelector("#activity").onactivity();
  },
};

const PAGES = { business, reminders, agent, swytchcode, data, device };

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
    line(t("business.currency"), t(`currency.${b.currency}`), t("business.currencyNote")),
    ...b.pipelines.map((p, i) => line(t(i ? "pipe.other" : "pipe.first"), p.name, b.stages.filter(s => s.pipeline === p.id).map(s => s.name).join(" → "),
      button(t("pipe.steps"), () => editSteps(p)), button(t("pipe.rename"), () => namePipeline(p), { flat: true }),
      i ? button(t("pipe.remove"), () => confirm({ title: t("pipe.removeTitle", { name: p.name }), text: t("pipe.removeText"), yes: t("pipe.remove"), run: async () => { await quiet("remove_pipeline", { id: p.id }); await refresh(); } }), { flat: true }) : null)),
    line(t("pipe.more"), "", t("pipe.moreNote"), button(t("pipe.add"), () => namePipeline(null))),
    ...["contact", "deal"].map(on => line(t(`field.on.${on}`), fieldsOf(on).map(f => f.name).join(", ") || t("field.none"), null, button(t("field.manage"), () => editFields(on)))));
}

const namePipeline = p => form({ title: t(p ? "pipe.rename" : "pipe.add"), yes: t("page.save"), fields: [{ key: "name", label: t("contact.name"), value: p?.name }],
  save: async v => { await quiet("save_pipeline", { id: p?.id ?? null, name: v.name }); await refresh(); } });

/** Every step of a pipeline in one list. Nothing changes until Save, and then all of it at once. */
export function editSteps(p) {
  const old = S.crm.business.stages.filter(s => s.pipeline === p.id), steps = old.map(s => ({ ...s })), moves = {};
  const box = el("div", { className: "steps" });
  const num = (s, key, max) => el("input", { type: "number", min: 0, max, value: s[key] ?? "", placeholder: t(`pipe.${key}`), ariaLabel: t(`pipe.${key}Of`, { name: s.name }), oninput: ev => { s[key] = ev.target.value === "" ? null : Number(ev.target.value); } });
  const mark = (sign, label, run, disabled = false) => { const b = button(sign, run, { flat: true, title: label, disabled }); b.ariaLabel = label; return b; };
  const swap = (i, to) => { [steps[i], steps[to]] = [steps[to], steps[i]]; paint(); box.querySelectorAll("li")[to]?.querySelector("input").focus(); };
  const paint = () => {
    const gone = old.filter(o => !steps.some(s => s.id === o.id));
    box.replaceChildren(el("ol", {}, ...steps.map((s, i) => el("li", {},
      el("input", { type: "text", value: s.name, maxLength: 60, ariaLabel: t("pipe.stepName", { n: i + 1 }), oninput: ev => { s.name = ev.target.value; } }),
      el("small", {}, t(`pipe.${s.outcome}`)), num(s, "chance", 100), num(s, "stale_days", 3650),
      mark("↑", t("pipe.up", { name: s.name }), () => swap(i, i - 1), !i), mark("↓", t("pipe.down", { name: s.name }), () => swap(i, i + 1), i === steps.length - 1),
      mark("×", t("pipe.drop", { name: s.name }), () => { steps.splice(i, 1); paint(); })))),
      el("div", { className: "actions" }, ...["open", "won", "lost"].map(outcome => button(t(`pipe.add.${outcome}`), () => { steps.push({ id: null, name: "", outcome, chance: null, stale_days: null }); paint(); box.querySelector("li:last-child input").focus(); }, { flat: true }))),
      ...gone.map(g => el("label", { className: "field" }, el("span", {}, t("pipe.moveTo", { name: g.name })), el("select", { onchange: ev => { moves[g.id] = ev.target.value; } },
        el("option", { value: "" }, t("pipe.choose")), ...steps.filter(s => s.id).map(s => el("option", { value: s.id, selected: moves[g.id] === s.id }, s.name))))));
  };
  paint();
  confirm({ title: t("pipe.stepsOf", { name: p.name }), text: [el("p", { className: "small quiet" }, t("pipe.stepsText")), box], yes: t("page.save"), roomy: true, run: async () => {
    const chosen = Object.fromEntries(Object.entries(moves).filter(([from, to]) => to && !steps.some(s => s.id === from)));
    await quiet("save_stages", { pipeline: p.id, moves: chosen, stages: steps.map(({ id, name, outcome, chance, stale_days }) => ({ id, name, outcome, chance, stale_days })) });
    await refresh();
  } });
}

/** What to be reminded of, when, and how much of it may show on the screen of this computer. */
async function reminders(out) {
  let r = (await quiet("app_settings")).reminders;
  const save = async change => {
    out.textContent = "";
    try { r = (await quiet("save_reminders", { reminders: { ...r, ...change } })).reminders; } catch (e) { out.textContent = String(e); throw e; }
  };
  const on = (key, label) => toggle(t(label), r[key], v => save({ [key]: v }));
  const time = (key, label) => { const i = el("input", { type: "time", ariaLabel: t(label), value: r[key], onchange: () => save({ [key]: i.value }).catch(() => { i.value = r[key]; }) }); return i; };
  const before = el("select", { ariaLabel: t("remind.before"), onchange: () => save({ before: Number(before.value) }).catch(() => { before.value = r.before; }) }, ...[0, 5, 10, 15, 30, 60].map(m => el("option", { value: m, selected: m === r.before }, m ? t("remind.minutes", { n: m }) : t("remind.exact"))));
  const what = (key, name) => el("label", { className: "row" }, on(key, name), el("span", {}, t(name)));
  return lines(
    line(t("remind.desktop"), on("desktop", "remind.desktop"), t("remind.desktopNote"), act(out, t("remind.test"), () => quiet("test_reminder"))),
    line(t("remind.details"), on("details", "remind.details"), t("remind.detailsNote")),
    line(t("remind.about"), el("div", { className: "toggles" }, what("tasks", "remind.tasks"), what("meetings", "remind.meetings"), what("approvals", "remind.approvals"))),
    line(t("remind.before"), before, t("remind.beforeNote")),
    line(t("remind.morning"), time("morning", "remind.morning"), t("remind.morningNote")),
    line(t("remind.quiet"), el("div", { className: "row" }, on("quiet", "remind.quiet"), time("quiet_from", "remind.from"), t("remind.until"), time("quiet_to", "remind.to")), t("remind.quietNote")));
}

/** The custom fields of one kind of record: rename, remove, put back, add. */
function editFields(on) {
  const all = S.crm.business.fields.filter(f => f.on === on);
  const save = (f, input) => quiet("save_field", { id: f?.id ?? null, on, kind: f?.kind ?? input.kind, input: input.input });
  const one = f => form({ title: f?.name ?? t("field.add"), yes: t("page.save"), note: f ? t(`field.kind.${f.kind}`) : t("field.kindNote"),
    fields: [{ key: "name", label: t("contact.name"), value: f?.name },
      ...(f ? [] : [{ key: "kind", label: t("field.kind"), options: ["text", "number", "date", "choice", "yes_no", "link"].map(k => [k, t(`field.kind.${k}`)]) }]),
      ...(!f || f.kind === "choice" ? [{ key: "options", label: t("field.options"), value: f?.options.join(", "), hint: t("field.optionsHint") }] : [])],
    save: async v => {
      const options = (v.options ?? "").split(",").map(x => x.trim()).filter(Boolean);
      await save(f, { kind: v.kind, input: { name: v.name, options } });
      await refresh();
    } });
  const d = confirm({ title: t(`field.on.${on}`), yes: t("field.add"), no: t("page.close"), note: t("field.removeNote"), run: () => { setTimeout(() => one(null)); },
    text: [el("ul", { className: "rows" }, ...all.map(f => el("li", {}, el("div", { className: "grow" }, el("strong", {}, f.name), el("small", {}, t(f.removed ? "field.removed" : `field.kind.${f.kind}`))),
      f.removed ? null : button(t("contact.edit"), () => { d.close(); one(f); }, { flat: true, title: t("field.editOf", { name: f.name }) }),
      button(t(f.removed ? "field.back" : "deal.remove"), async () => { try { await save(f, { input: { removed: !f.removed } }); d.close(); await refresh(); } catch (e) { say(String(e), true); } }, { flat: true, title: t(f.removed ? "field.backOf" : "field.removeOf", { name: f.name }) }))))] });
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
    line(t("settings.swytchcode"), d.cli || t("setup.cliTitle"), d.runtime,
      !d.cli ? button(t("setup.cliTitle"), () => go("signin")) : null),
    line(t("settings.account"), d.token || d.environment ? t("settings.withKey") : d.session ?? t("settings.signedOut"),
      // swy uses a key before the browser sign-in, so the line names what is really in use.
      !d.session ? null : d.token ? t("settings.keyWins", { who: d.session }) : d.environment ? null : t("settings.withBrowser"),
      d.session && d.token ? button(t("settings.chooseSignIn"), () => go("signin"))
        : d.session ? button(t("setup.out"), signOut)
        : d.environment || !d.cli ? null : button(t("setup.existing"), () => go("signin"))),
    line(t("setup.key"), t(d.token ? "settings.saved" : d.environment ? "settings.keyEnv" : "settings.keyNone"), t("settings.keyNote"),
      button(t(d.token ? "settings.replace" : "settings.add"), addKey), d.token ? button(t("settings.forget"), forgetKey) : null),
    line(t("settings.workspace"), d.workspace || t("settings.workspaceDefault"), t("settings.workspaceHint"), button(t("settings.change"), ev => busy(ev.currentTarget, async () => {
      out.textContent = "";
      try { await chooseWorkspace(again); } catch (e) { out.textContent = connectionProblem(e); }
    }))),
    line(t("settings.usage"), spent ? usageOf(spent) : t("settings.unknown"), spent ? usageNote(spent) : null));
}

const statusOf = async which => {
  if (which === "hermes") {
    const status = await quiet("hermes_status").catch(() => null);
    if (status) status.canInstall = await quiet("assistant_cli", { which }).then(c => c[1]).catch(() => false);
    return status;
  }
  const [cli, running] = await Promise.all([quiet("assistant_cli", { which }).catch(() => [false]), quiet("agent_port_open", { which }).catch(() => false)]);
  return { installed: cli[0], canInstall: cli[1], running };
};
const runs = (h, name) => !h ? chip("quiet", t("agent.unknown", { name })) : !h.installed ? chip("quiet", t("agent.notInstalled")) : h.running ? chip("ok", t("agent.running")) : chip("quiet", t("agent.stopped"));

/** The assistant's own program: choose it, start it, its model, its key and its limits. */
async function agent(out) {
  const which = S.assistant, name = AGENTS[which];
  const programs = await quiet("assistant_programs").catch(() => null);
  const detected = programs && new Set(programs);
  const others = { zeroclaw: "ZeroClaw", nemoclaw: "NemoClaw", codex: "Codex", claude: "Claude Code",
    opencode: "OpenCode", gemini: "Gemini CLI", goose: "Goose", aider: "Aider", copilot: "GitHub Copilot",
    "cursor-agent": "Cursor Agent", qwen: "Qwen Code", "kiro-cli": "Kiro CLI", ollama: "Ollama" };
  const programsOnDisk = line(t("agent.tools"), detected
    ? Object.entries(others).filter(([id]) => detected.has(id)).map(([, label]) => label).join(", ") || t("agent.noneFound")
    : t("agent.scanFailed"), t("agent.toolsNote"), button(t("setup.cliAgain"), again));
  const pick = el("select", { ariaLabel: t("setup.agent"), onchange: async () => {
    const next = pick.value;
    pick.value = which;
    const select = async () => { await setAssistant(next); again(); };
    if (next !== "none" && !detected) { out.textContent = t("agent.scanFailed"); return; }
    if (next !== "none" && detected.has(next)) {
      return confirm({ title: t("agent.reuse", { name: AGENTS[next] }), text: t(next === "hermes" ? "agent.hermesNote" : "agent.openclawNote"),
        note: t("agent.permission"), yes: t("agent.accept"), run: select });
    }
    try { await setAssistant(next); } catch (e) { out.textContent = String(e); return; }
    again();
  } }, ...["none", ...Object.keys(AGENTS)].map(v => el("option", { value: v, selected: v === which }, AGENTS[v] ?? t("agent.none"))));
  const chosen = line(t("setup.agent"), pick, t(which === "hermes" ? "agent.hermesNote" : which === "openclaw" ? "agent.openclawNote" : "agent.noneNote"));
  if (!name) return lines(chosen, programsOnDisk);
  const own = which === "hermes";
  const [h, key] = await Promise.all([statusOf(which), quiet("agent_key_status", { which }).catch(() => null)]);
  const redo = (label, run, opts) => act(out, label, async () => { await run(); again(); }, opts);
  const forget = (title, words, command, args) => button(t("settings.forget"), () => confirm({ title, text: words, yes: t("settings.forget"), run: async () => { await quiet(command, args); again(); } }));
  // A running Hermes reads its model and key when it starts.
  const fresh = async () => { if (own && h?.running) await restartHermes(); again(); };
  const install = () => { say(t("agent.installing")); return installAgent(which); };
  const box = h?.sandbox;
  return lines(chosen,
    programsOnDisk,
    line(t("agent.program"), runs(h, name), h && !h.installed && detected?.has(which) ? t("agent.otherPath") : own ? null : t("agent.ownProgram"),
      !h || h.installed || detected?.has(which) || !h.canInstall ? null : redo(t("agent.install", { name }), install),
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
    line(t("data.history"), t("data.historyText")),
    line(t("import.title"), t("import.line"), null, button(t("import.choose"), () => go("import"))),
    line(t("export.title"), t("export.line"), t("export.lineNote"), button(t("export.all"), () => exportFile("export_all", {}, t("export.all")))),
    line(t("backup.title"), t("backup.text"), t("backup.note"), button(t("backup.make"), makeBackup), button(t("backup.restore"), restoreBackup, { flat: true })));
}

const secret = key => { const i = el("input", { type: "password", autocomplete: "new-password" }); return [el("label", { className: "field" }, el("span", {}, t(key)), i), i]; };

function makeBackup() {
  const [first, one] = secret("backup.pass"), [again, two] = secret("backup.again");
  confirm({ title: t("backup.make"), text: [t("backup.passText"), first, again], yes: t("backup.make"), run: async () => {
    if (one.value !== two.value) throw t("backup.differ");
    const path = await quiet("back_up", { passphrase: one.value });
    one.value = two.value = "";
    keep("backedUp", "yes");
    // This dialog closes first.
    setTimeout(() => confirm({ title: t("backup.done"), text: el("code", {}, path), note: t("backup.doneNote"), yes: t("page.close"), no: null, run: () => {} }));
  } });
  one.focus();
}

function restoreBackup() {
  const file = el("input", { type: "file", accept: ".swytchflow" }), [field, pass] = secret("backup.pass");
  confirm({ title: t("backup.restore"), text: [t("backup.restoreText"), el("label", { className: "field" }, el("span", {}, t("backup.file")), file), field], note: t("backup.restoreNote"), yes: t("backup.restoreYes"), run: async () => {
    if (!file.files[0]) throw t("backup.noFile");
    await quiet("restore_backup", await packed(pass.value, file.files[0]));
    pass.value = "";
    await refresh();
    say(t("backup.restored"));
  } });
  file.focus();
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
    line(t("steps.title"), t("steps.line"), null, button(t("steps.show"), () => { keep("steps", ""); go("today"); })),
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
