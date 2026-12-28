// The way an action takes: written, approved by a person, passed on by Swytchcode, sent by an app.
// Each step shows its real state on this computer and what it gets to see.
import { el, icon, chip, quiet } from "./ui.js";
import { S, needsPerson } from "./state.js";
import { AGENTS } from "./gateway.js";
import { t, plural } from "./strings.js";

export async function flow({ upright = false } = {}) {
  const [agent, doctor] = await Promise.all([quiet("readiness").then(r => r.agent).catch(() => "off"), quiet("doctor").catch(() => S.doctor ?? {})]);
  const name = AGENTS[S.assistant], waiting = S.crm.drafts.filter(needsPerson).length;
  const signedIn = doctor.session || doctor.token || doctor.environment;
  const steps = [
    ["edit", "write", !name ? chip("quiet", t("flow.noAgent")) : agent === "running" ? chip("ok", t("chat.ready", { name })) : chip("quiet", t("chat.stopped", { name }))],
    ["approvals", "approve", waiting ? chip("pending", plural("flow.waiting", waiting)) : chip("quiet", t("flow.none"))],
    ["engine", "send", signedIn ? chip("ok", t("flow.signedIn")) : chip("quiet", t("flow.signedOut"))],
    ["apps", "app", chip("quiet", t("flow.noApps"))],
  ];
  return el("ol", { className: upright ? "flow upright" : "flow" }, ...steps.map(([ico, key, state]) => el("li", { className: key === "approve" ? "yours" : "" },
    el("span", { className: "station" }, icon(ico, 22)), el("div", {}, el("strong", {}, t(`flow.${key}`)), state, el("small", {}, t(`flow.${key}Sees`))))));
}
