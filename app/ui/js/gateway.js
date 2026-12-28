// The agent on this computer: Hermes or OpenClaw. No key or
// result of one agent is ever shown for the other, and a typed key leaves the page once it is saved.
import { el, button, quiet, busy, confirm, listen } from "./ui.js";
import { S } from "./state.js";
import { t } from "./strings.js";

export const AGENTS = { hermes: "Hermes", openclaw: "OpenClaw" };

/** The chat exists only with an assistant. */
export const chatOn = () => !!AGENTS[S.assistant];

export const canStart = h => !!h?.installed && !h.running && !!(h.gemini || h.signed_in);

/** Start Hermes and wait until it answers. Throws a sentence the person can act on. */
export async function startHermes() {
  try { await quiet("start_hermes", { agentic: true }); } catch { throw t("agent.startFailed"); }
  for (let i = 0; i < 45; i++) {
    if (await quiet("agent_port_open", { which: "hermes" }).catch(() => false)) return;
    await new Promise(resolve => setTimeout(resolve, 1000));
  }
  throw t("agent.startSlow");
}
/** False when Hermes was started outside SwytchFlow: then it is not ours to stop. */
export async function stopHermes() {
  let stopped;
  try { stopped = await quiet("stop_hermes"); } catch { throw t("agent.stopFailed"); }
  if (!stopped) throw t("agent.notOurs");
}
export async function restartHermes() {
  await stopHermes();
  await startHermes();
}

/** App launch: the app stops the Hermes it started when it closes, so the chat would find
 * nobody listening after a restart. Start it again when it is set up. Never waits, never asks. */
export async function autoStartHermes() {
  if (S.assistant !== "hermes" || !chatOn()) return;
  try {
    if (canStart(await quiet("hermes_status"))) await quiet("start_hermes", { agentic: true });
  } catch { /* the chat shows "Hermes isn't running" with a Start button */ }
}

// Without a browser here, ChatGPT signs in with a code: open its page on any device and type the code.
let code = null;
listen("hermes-device-code", ({ payload }) => {
  code = payload;
  document.querySelectorAll(".devicecode").forEach(paintCode);
});
function paintCode(box) {
  box.hidden = !code;
  if (code) box.replaceChildren(el("p", {}, t(code.opened ? "agent.codePageOpened" : "agent.codePage", { page: code.page })), el("p", { className: "lead" }, el("code", {}, code.code)), el("small", {}, t("agent.codeOnly")));
}
export function codeBox() {
  const box = el("div", { className: "devicecode", role: "status" });
  paintCode(box);
  return box;
}
export async function signInChatGPT() {
  try { await quiet("hermes_sign_in"); } catch { throw t("agent.chatgptFailed"); } finally { code = null; }
}

export async function installAgent(which) {
  try { await quiet("assistant_install", { which }); } catch { throw t("agent.installFailed"); }
}

const secret = label => el("input", { type: "password", autocomplete: "off", spellcheck: false, ariaLabel: label });
/** Paste a Gemini key. It goes to the keychain and to Hermes only. */
export function askGeminiKey(done) {
  const key = secret(t("agent.gemini"));
  confirm({ title: t("agent.geminiTitle"), text: [t("agent.geminiText"), key], note: t("setup.keySaved"), yes: t("agent.saveKey"), run: async () => {
    if (!key.value.trim()) throw t("setup.keyEmpty");
    try { await quiet("save_gemini_key", { key: key.value }); } catch { throw t("agent.geminiBad"); } finally { key.value = ""; }
    await done();
  } });
  key.focus();
}
/** The key an agent's own program asks for. */
export function askAgentKey(which, done) {
  const key = secret(t("agent.key"));
  confirm({ title: t("agent.keyTitle", { name: AGENTS[which] }), text: [t("agent.keyText"), key], note: t("setup.keySaved"), yes: t("agent.saveKey"), run: async () => {
    if (!key.value.trim()) throw t("setup.keyEmpty");
    try { await quiet("save_agent_key", { which, key: key.value }); } finally { key.value = ""; }
    await done();
  } });
  key.focus();
}

export const modelName = h => t(h?.gemini ? "agent.modelGemini" : h?.signed_in ? "agent.modelChatgpt" : "agent.modelNone");
