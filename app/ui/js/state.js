// What the window remembers between screens. Secrets never live here: they stay in the keychain.
import { quiet } from "./ui.js";

export const S = {
  doctor: null,        // is Swytchcode signed in, does the keychain open
  crm: null,           // the last crm_view: business, contacts, companies, deals, tasks, drafts
  assistant: "none",   // hermes | openclaw | none, kept in the app's settings.json
};

/** Read the whole CRM again. Every screen draws from this one copy, so they agree. */
export async function load() {
  S.crm = await quiet("crm_view");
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

export const contactOf = id => S.crm.contacts.find(c => c.id === id);
export const dealOf = id => S.crm.deals.find(d => d.id === id);
export const companyOf = c => S.crm.companies.find(x => x.id === c?.company_id)?.name ?? "";
export const stageOf = d => S.crm.business.stages.find(s => s.id === d.stage);
export const isOpen = d => (stageOf(d)?.outcome ?? "open") === "open";
/** What this kind of business calls a deal: Project, Booking, Order. */
export const dealWord = () => S.crm.templates.find(x => x.id === S.crm.business?.template)?.deal ?? "Deal";
export const needsPerson = d => ["waiting", "sending", "unknown"].includes(d.state);
