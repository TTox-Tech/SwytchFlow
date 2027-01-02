// Apps: how something leaves this computer, and every app planned for it, by the job it does.
// Nothing here pretends to work. An app is named in words with our own icon for its kind: most owners
// allow their logo only under their own licence, so no logo is shown until we hold that permission.
import { el, icon, chip, head, table, button } from "../ui.js";
import { go } from "../app.js";
import { flow } from "../flow.js";
import { t } from "../strings.js";

const GROUPS = {
  mail: [["gmail", "Gmail", "email"], ["calendar", "Google Calendar", "meeting"]],
  talk: [["slack", "Slack", "team"], ["whatsapp", "WhatsApp", "chat"], ["twilio", "Twilio", "phone"], ["telegram", "Telegram", "send"], ["zoom", "Zoom", "video"]],
  pay: [["razorpay", "Razorpay", "rupee"], ["stripe", "Stripe", "card"]],
  files: [["drive", "Google Drive", "folder"], ["sheets", "Google Sheets", "sheet"], ["dropbox", "Dropbox", "parcel"], ["notion", "Notion", "page"]],
  enterprise: [["salesforce", "Salesforce", "lead"], ["sap", "SAP S/4HANA", "lead"]],
  leads: [["hubspot", "HubSpot", "lead"]],
};

export default {
  async render(main) {
    main.append(head(t("apps.title"), t("apps.text"), button(t("setup.cliTitle"), () => go("settings", { tab: "swytchcode" }))), el("section", { className: "way" }, el("h2", {}, t("flow.title")), await flow()),
      ...Object.entries(GROUPS).map(([group, apps]) => el("section", { className: "appgroup" }, el("h2", {}, t(`apps.group.${group}`)),
        table([t("apps.name"), t("apps.does"), t("apps.shares"), ""], apps.map(([key, name, ico]) => [
          el("div", { className: "person" }, el("span", { className: "tile" }, icon(ico, 20)), el("strong", {}, name)), { note: t(`apps.${key}`) }, { note: t(`apps.${key}.gets`) }, group === "enterprise" ? button(t("apps.importPeople", { name }), () => go("import")) : chip("quiet", t("apps.notYet"))]), t(`apps.group.${group}`)))),
      el("p", { className: "small quiet" }, t("apps.names")));
  },
};
