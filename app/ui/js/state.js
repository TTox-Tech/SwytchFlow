// What the window remembers between screens. Secrets never live here: they stay in the keychain.
import { quiet } from "./ui.js";

/** Small choices of this window, such as the width of a panel. Never a record. */
export const kept = key => { try { return localStorage.getItem(key); } catch { return null; } };
export const keep = (key, value) => { try { localStorage.setItem(key, value); } catch { /* it then lasts until the window closes */ } };

export const S = {
  doctor: null,        // is Swytchcode signed in, does the keychain open
  crm: null,           // the last crm_home: the business, its totals, the next tasks and what waits for a person
  assistant: "none",   // hermes | openclaw | none, kept in the app's settings.json
};

/** Read what every screen shares. Each screen asks for its own list or record itself. */
export async function load() {
  S.crm = await quiet("crm_home");
  return S.crm;
}

export async function loadSettings() {
  const saved = await quiet("app_settings").catch(() => null);
  S.assistant = saved?.agent ?? "none";
}

export async function setAssistant(agent) {
  S.assistant = agent;
  await quiet("save_app_settings", { agent, mode: "agentic" });
}

export const stageOf = d => S.crm.business.stages.find(s => s.id === d.stage);
/** The custom fields of a kind of record that are in use. */
export const fieldsOf = on => S.crm.business.fields.filter(f => f.on === on && !f.removed);
/** What this kind of business calls a deal: Project, Booking, Order. */
export const dealWord = () => S.crm.templates.find(x => x.id === S.crm.business?.template)?.deal ?? "Deal";
