// Sign in to Swytchcode, from Settings. It is only needed to connect apps such as Gmail.
import { el, button, quiet, busy } from "../ui.js";
import { S } from "../state.js";
import { go } from "../app.js";
import { page as setupPage } from "./setup.js";
import { workspaceField } from "../workspace.js";
import { t } from "../strings.js";

const signedIn = d => !!(d?.session || d?.token || d?.environment);
// These come from the app in plain words. Anything else could carry details, so it is not shown.
const SAFE = /^(Workspace selection failed|Check the API key format|Project setup failed|Check the project workspace|Swytchcode refused the key|Unlock credential storage|Device busy)\./;
export const setupProblem = e => SAFE.test(String(e)) || String(e) === t("setup.incomplete") ? String(e) : t("setup.prepFailed");

export default {
  // `browser`: from Settings, sign in with the browser in place of the saved key.
  async render(main, { browser = false } = {}) {
    let visit = 0;  // a sign-in still waiting stops when the person moves to another step
    const show = (title, text, ...body) => {
      visit++;
      const page = setupPage(t(title), text, ...body);
      main.replaceChildren(page);
      document.title = `${t(title)} · SwytchFlow`;
      return page;
    };
    const foot = (...kids) => el("p", { className: "quiet small foot" }, ...kids);
    const refresh = async () => { S.doctor = await quiet("doctor").catch(() => S.doctor ?? {}); };

    const back = () => button(t("setup.cancel"), () => go("settings", { tab: "swytchcode" }), { flat: true });
    const done = () => go("settings", { tab: "swytchcode" });

    const first = () => !S.doctor?.cli ? noCli() : S.doctor.session && S.doctor.token ? choose() : signedIn(S.doctor) ? prepare(null) : signIn();

    const noCli = () => {
      const status = el("p", { role: "status", className: "small" });
      const retry = async () => {
        await refresh();
        if (main.isConnected) first();
      };
      const install = async () => {
        status.textContent = t("setup.installing");
        try { await quiet("install_swytchcode"); }
        catch { status.textContent = t("setup.installFailed"); return; }
        await refresh();
        if (!main.isConnected) return;
        if (!S.doctor?.cli) { status.textContent = t("setup.installBlocked"); return; }
        first();
      };
      show("setup.cliTitle", t("setup.cliText"), el("p", { className: "small quiet" }, S.doctor?.runtime),
        button(t("setup.install"), ev => busy(ev.currentTarget, install), { primary: true }),
        button(t("setup.cliAgain"), ev => busy(ev.currentTarget, retry)), back(), status);
    };

    const signIn = () => show("setup.signTitle", t("setup.signText"),
      el("p", { className: "small quiet" }, t("setup.found", { version: S.doctor.cli })),
      button(t("setup.browser"), ev => busy(ev.currentTarget, waitForBrowser), { primary: true }),
      button(t("setup.useKey"), apiKey), back());

    // Two sign-ins can be two Swytchcode accounts, so the person says which one counts.
    const choose = () => {
      const out = el("p", { role: "status", className: "small bad" });
      const use = (keep, label, primary) => button(t(label), ev => busy(ev.currentTarget, async () => {
        try { await quiet("keep_sign_in", { keep }); await refresh(); first(); } catch (e) { out.textContent = t(String(e).includes("is busy") ? "signin.busy" : "setup.whichFailed"); }
      }), { primary });
      show("setup.whichTitle", t("setup.whichText"),
        el("dl", {}, el("div", {}, el("dt", {}, t("setup.whichBrowser")), el("dd", {}, S.doctor.session)),
          el("div", {}, el("dt", {}, t("setup.key")), el("dd", {}, t("setup.whichKeyOwner")))),
        use("browser", "setup.useBrowser", true), use("key", "setup.keepKey"), out, foot(t("setup.whichNote")));
    };

    // Signed in with the browser. Asked for from Settings, that sign-in replaces the key.
    const signedInNow = async () => {
      if (browser && S.doctor?.token && S.doctor.session) {
        try { await quiet("keep_sign_in", { keep: "browser" }); await refresh(); } catch { /* both are still there: ask */ }
      }
      first();
    };

    const waitForBrowser = async () => {
      let pending;
      const mine = visit;
      try { pending = await quiet("swytchcode_login"); } catch { return failed(); }
      if (mine !== visit) return;
      if (!pending) { await refresh(); return signedInNow(); }
      const url = pending.manual;
      const copied = el("span", { role: "status" });
      // A link comes back only when no browser could be reached: then it is the way in, not a footnote.
      const field = url ? el("input", { value: url, readOnly: true, spellcheck: false, ariaLabel: t("setup.link"), onfocus: ev => ev.target.select() }) : null;
      const copy = async () => {
        field.focus();
        try { await navigator.clipboard.writeText(url); copied.textContent = t("setup.linkCopied"); }
        catch { copied.textContent = t("setup.linkByHand"); }
      };
      show("setup.waitTitle", t(url ? "setup.waitLink" : "setup.waitText"),
        el("p", { className: "state pending" }, el("span", { className: "dot", ariaHidden: "true" }), t("setup.waiting")),
        field, url ? button(t("setup.copyLink"), copy, { primary: true }) : button(t("setup.openAgain"), ev => busy(ev.currentTarget, waitForBrowser)),
        button(t("setup.cancel"), browser ? done : signIn, { flat: true }), copied);
      const now = visit, until = Date.now() + 10 * 60 * 1000;
      const poll = async () => {
        if (now !== visit || !main.isConnected) return;
        if (Date.now() > until) return failed();
        if (await quiet("swytchcode_session").catch(() => null)) {
          await refresh();
          if (now === visit) signedInNow();
          return;
        }
        setTimeout(poll, 3000);
      };
      setTimeout(poll, 3000);
    };
    const failed = () => show("setup.failTitle", t("setup.failText"),
      button(t("setup.again"), ev => busy(ev.currentTarget, waitForBrowser), { primary: true }), button(t("setup.useKey"), apiKey), back());

    const apiKey = (problem = "") => {
      const key = el("input", { id: "sc-key", type: "password", autocomplete: "off", spellcheck: false });
      const out = el("p", { role: "status", className: "small bad" }, typeof problem === "string" ? problem : "");
      const next = button(t("setup.continue"), ev => busy(ev.currentTarget, async () => {
        const token = key.value.trim();
        if (!token) { out.textContent = t("setup.keyEmpty"); key.setAttribute("aria-invalid", "true"); key.focus(); return; }
        key.value = "";
        await prepare(token);
      }), { primary: true });
      key.onkeydown = ev => { if (ev.key === "Enter") next.click(); };
      show("setup.keyTitle", t("setup.keyText"),
        el("label", { className: "field" }, el("span", {}, t("setup.key")), key, el("small", {}, t("setup.keySaved"))), out,
        next, button(t("setup.back"), signIn, { flat: true }));
      key.focus();
    };

    // Installs the rule pack once. A pasted key stays in this closure only.
    const prepare = async (token, pick = null) => {
      const ready = S.doctor?.configured && !token && !pick;
      show("setup.prepTitle", t("setup.prepText"), el("p", { className: "state pending", role: "status" }, el("span", { className: "dot", ariaHidden: "true" }), t("setup.prepWait")));
      try {
        // Set up already: only see that the workspace is one of the account now signed in.
        const names = ready ? await quiet("check_workspace") : await quiet("setup", { token, workspaceName: pick?.name ?? null, create: !!pick?.create });
        if (names) return workspace(token, names);
        if (ready) return done();
        await refresh();
        if (!S.doctor.configured || !signedIn(S.doctor)) throw t("setup.incomplete");
        done();
      } catch (e) {
        const why = String(e);
        if (ready && !/not signed in|refused/i.test(why)) return done();
        if (why.startsWith("Policy pack differs.")) return rules(token);
        const text = setupProblem(why);
        if (token) return apiKey(text);
        show("setup.prepFailTitle", text, button(t("setup.again"), () => prepare(null), { primary: true }), back());
      }
    };
    const workspace = (token, names) => {
      const pick = workspaceField(names), out = el("p", { role: "status", className: "small bad" });
      show("workspace.title", t("workspace.text"), pick.view,
        button(t("setup.continue"), ev => busy(ev.currentTarget, async () => {
          try { await prepare(token, pick.value()); } catch (e) { out.textContent = String(e); }
        }), { primary: true }), out, foot(t("workspace.later")));
    };
    // The installed policy is from another version, or was edited. It is never replaced silently.
    const rules = token => {
      const out = el("p", { role: "status", className: "small" });
      show("setup.rulesTitle", t("setup.rulesText"),
        button(t("setup.rulesUse"), ev => busy(ev.currentTarget, async () => {
          try { await quiet("replace_policy_pack"); } catch (e) { out.textContent = String(e); return; }
          await prepare(token);
        }), { primary: true }), out, foot(t("setup.rulesNote")));
    };

    await (browser && S.doctor?.cli ? waitForBrowser() : first());
  },
};
