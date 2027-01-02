// The window in a real browser, with the app's commands answered by a small stand-in. It walks the
// main path on every screen and fails on any script error, missing sentence, sideways overflow or WCAG 2.2 AA problem that axe can find.
// Run: node tests/ui_smoke.cjs [folder for screenshots]. Needs Playwright and its Chromium.
const { chromium } = require("playwright");
const http = require("node:http"), fs = require("node:fs"), path = require("node:path"), assert = require("node:assert/strict");

const UI = path.join(__dirname, "../app/ui"), SHOTS = process.argv[2];
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".svg": "image/svg+xml" };
const CSP = JSON.parse(fs.readFileSync(path.join(__dirname, "../app/src-tauri/tauri.conf.json"))).app.security.csp;

// Colours, sizes and fonts come from the tokens at the top of the sheet, so both themes stay complete.
const css = fs.readFileSync(path.join(UI, "style.css"), "utf8"), rules = css.slice(css.indexOf("* { box-sizing"));
assert.deepEqual(rules.match(/#[\da-f]{3,8}\b(?=[^{}]*[;}])|font-size: [\d.]+px|font-family: (?!var|inherit)[^;]+/gi) ?? [], [], "style.css uses a colour, size or font outside the tokens");

// Every icon a file names has a drawing.
const drawn = new Set([...fs.readFileSync(path.join(UI, "js/icons.js"), "utf8").matchAll(/^  (\w+): \[/gm)].map(m => m[1]));
for (const f of fs.readdirSync(path.join(UI, "js"), { recursive: true }).filter(f => /^(?!vendor).*\.js$/.test(f)))
  for (const [, name] of fs.readFileSync(path.join(UI, "js", f), "utf8").matchAll(/(?:\bicon\(|\bico: |\bfact\()"(\w+)"/g)) assert.ok(drawn.has(name), `${f} names the icon "${name}", which does not exist`);

// Runs in the page. Only what the screens rely on; the real rules are tested in Rust.
function backend() {
  const store = JSON.parse(sessionStorage.getItem("db") || "null") ?? { business: null, contacts: [], companies: [], deals: [], tasks: [], drafts: [], notes: [], activities: [], history: [], views: [], parts: [] };
  const stage = (name, outcome) => ({ id: name.toLowerCase().replaceAll(" ", "_"), pipeline: "main", name, outcome });
  const templates = [{ id: "general", name: "Any business", deal: "Deal", stages: ["New", "Talking", "Quote sent", "Deciding"], won: "Won", lost: "Lost", quiet_days: 14, fields: [] },
    { id: "agency", name: "Agency or freelancer", deal: "Project", stages: ["Enquiry", "Discovery call", "Proposal sent", "Negotiation"], won: "Signed", lost: "Lost", quiet_days: 14, fields: ["Service"] }];
  let ids = 100;
  const now = () => new Date().toISOString(), id = () => `x${++ids}`;
  const did = (what, by = "person") => store.history.unshift({ seq: ++ids, at: now(), by, what, undone: false });
  const put = (list, key, input, fresh) => {
    let r = store[list].find(x => x.id === key);
    if (!r) store[list].push(r = { id: id(), created: now(), ...fresh });
    return Object.assign(r, input, { updated: now() });
  };
  const needs = d => ["waiting", "sending", "unknown"].includes(d.state);
  const company = c => store.companies.find(x => x.id === c.company_id) ?? null;
  const named = x => ({ ...x, contact: store.contacts.find(c => c.id === x.contact_id)?.name ?? null, deal: store.deals.find(d => d.id === x.deal_id)?.title ?? null,
    ...("stage_since" in x ? { company: company(store.contacts.find(c => c.id === x.contact_id))?.name ?? null, next_task: store.tasks.find(k => k.deal_id === x.id && !k.done)?.title ?? null, next_due: store.tasks.find(k => k.deal_id === x.id && !k.done)?.due ?? null } : {}) });
  const value = deals => { const sum = {}; for (const d of deals) if (d.amount != null) sum[d.currency] = (sum[d.currency] ?? 0) + d.amount; return sum; };
  const listeners = {}, calls = window.calls = [];
  const commands = {
    doctor: () => ({ runtime: "linux", environment: false, workspace: null, configured: false, cli: window.noTool ? null : "swy 2.28.5", token: false, locked: window.locked ?? false, session: null }),
    app_settings: () => ({ agent: store.agent ?? "none", mode: "agentic", stored: true, reminders: store.reminders ?? { desktop: true, details: false, before: 10, morning: "09:00", quiet: false, quiet_from: "21:00", quiet_to: "08:00", tasks: true, meetings: true, approvals: true } }),
    save_app_settings: a => { store.agent = a.agent; },
    save_reminders: a => { store.reminders = a.reminders; return commands.app_settings(); },
    test_reminder: () => null,
    see_notices: () => { store.seen = true; },
    change_task: a => { const was = store.tasks.find(x => x.id === a.id); did(`Moved ${was.title}`); return put("tasks", a.id, a.change); },
    move_activity: a => { did("Moved a call"); return put("activities", a.id, { at: new Date(a.at).toISOString() }); },
    draft_meeting: a => put("drafts", null, { contact_id: a.contactId, deal_id: null, by: "person", state: "waiting", note: "", hash: "h1", action: { kind: "meeting", with: "x", title: a.title, starts: a.starts, minutes: a.minutes } }),
    crm_agenda: a => ({ cut: false, tasks: store.tasks.filter(x => x.due >= a.from && x.due <= a.to).map(named), plans: [...store.activities.map(x => ({ ...named(x), state: "" })),
      ...store.drafts.filter(d => d.action.kind === "meeting" && needs(d)).map(d => ({ kind: "invite", id: d.id, title: d.action.title, at: new Date(d.action.starts).toISOString(), minutes: d.action.minutes, contact_id: d.contact_id, contact: named(d).contact, state: d.state }))] }),
    crm_home: () => {
      const outcome = d => store.business.stages.find(s => s.id === d.stage).outcome, stages = {};
      for (const d of store.deals) { const x = stages[d.stage] ??= [0, {}]; x[0]++; if (d.amount != null) x[1][d.currency] = (x[1][d.currency] ?? 0) + d.amount; }
      const open = store.deals.filter(d => outcome(d) === "open");
      return structuredClone({ business: store.business, templates, currencies: ["INR", "USD", "GBP"], tasks: store.tasks.filter(x => !x.done).map(named), waiting: store.drafts.filter(needs).map(named),
        notices: store.tasks.filter(x => !x.done && x.due && x.due <= new Date().toLocaleDateString("sv")).map(x => ({ kind: "task", id: x.id, at: x.due + (x.time ? `T${x.time}` : ""), told: now(), seen: !!store.seen, title: x.title, contact: named(x).contact })),
        summary: { samples: !!store.samples, contacts: store.contacts.length, companies: store.companies.length, open_deals: open.length, open_value: value(open), won_deals: 0, won_value: {}, open_tasks: 0, waiting_drafts: 0, stages } });
    },
    crm_contacts: ({ query }) => {
      const rows = store.contacts.map(c => ({ ...c, company: company(c)?.name ?? "", next_task: "", next_due: "", open_deals: 0 }));
      if (window.broken) throw "The disk is full.";
      rows.sort((a, b) => a.name.localeCompare(b.name) * (query.descending ? -1 : 1));
      const fits = c => (query.filter?.rules ?? []).every(r => { const v = String({ place: company(c)?.address, last_touch: c.created }[r.field] ?? c[r.field] ?? ""); return r.op === "has" ? v.toLowerCase().includes(r.value.toLowerCase()) : r.op === "empty" ? !v : r.op === "older" ? v && v < new Date(Date.now() - r.value * 864e5).toISOString() : true; });
      return { rows: rows.filter(c => fits(c) && JSON.stringify(c).toLowerCase().includes((query.search ?? "").toLowerCase())), next: null };
    },
    crm_companies: ({ query }) => ({ rows: store.companies.map(k => ({ ...k, people: store.contacts.filter(c => c.company_id === k.id).length, open_deals: 0 })).filter(k => JSON.stringify(k).toLowerCase().includes((query.search ?? "").toLowerCase())), next: null }),
    company_card: a => { const k = store.companies.find(x => x.id === a.id), people = store.contacts.filter(c => c.company_id === a.id); if (!k) throw "That company is gone."; return structuredClone({ company: k, people, people_count: people.length, deals: store.deals.filter(d => people.some(c => c.id === d.contact_id)).map(named) }); },
    delete_company: a => { store.companies = store.companies.filter(k => k.id !== a.id); for (const c of store.contacts) if (c.company_id === a.id) c.company_id = null; did("Removed a company"); },
    crm_views: a => store.views.filter(v => v.on === a.on),
    save_view: a => put("views", a.id, structuredClone(Object.fromEntries(Object.entries(a.input))), { on: a.on, pinned: true }),
    delete_view: a => { store.views = store.views.filter(v => v.id !== a.id); },
    update_contacts: a => { for (const c of store.contacts) if (a.ids.includes(c.id)) c.tags = [...new Set([...c.tags, ...a.input.add_tags])]; did(`Changed ${a.ids.length} contacts`); return a.ids.length; },
    duplicates: () => { const same = store.contacts.filter(c => c.phone && store.contacts.some(o => o !== c && o.phone === c.phone)); return same.length ? [{ why: "phone", contacts: structuredClone(same) }] : []; },
    merge_contacts: a => { const [k, g] = [a.keep, a.gone].map(x => store.contacts.find(c => c.id === x)); for (const f of a.take) k[f] = g[f]; store.contacts = store.contacts.filter(c => c !== g); did(`Merged ${g.name} into ${k.name}`); return k; },
    crm_search: a => { const has = x => JSON.stringify(x).toLowerCase().includes(a.words.toLowerCase()); return [...store.contacts.filter(c => has([c, company(c)?.name])).map(c => ({ kind: "contact", id: c.id, title: c.name, detail: company(c)?.name ?? "" })), ...store.deals.filter(has).map(d => ({ kind: "deal", id: d.id, title: d.title, detail: named(d).contact })), ...store.companies.filter(has).map(k => ({ kind: "company", id: k.id, title: k.name, detail: k.domain ?? "" }))]; },
    deal_card: a => { const deal = store.deals.find(d => d.id === a.id), of = list => store[list].filter(x => x.deal_id === a.id); if (!deal) throw "That deal is gone."; const contact = store.contacts.find(c => c.id === deal.contact_id); return structuredClone({ deal, contact, company: company(contact), people: of("parts").map(named), tasks: of("tasks"), drafts: of("drafts") }); },
    crm_forecast: a => {
      const months = {}, of = d => store.business.stages.find(s => s.id === d.stage), won = store.deals.filter(d => of(d).pipeline === a.pipeline && of(d).outcome === "won");
      for (const d of store.deals.filter(d => of(d).pipeline === a.pipeline && of(d).outcome === "open")) { const m = months[d.closes.slice(0, 7)] ??= { count: 0, value: {}, likely: {} }; m.count++; if (d.amount != null) { m.value[d.currency] = (m.value[d.currency] ?? 0) + d.amount; if (of(d).chance != null) m.likely[d.currency] = (m.likely[d.currency] ?? 0) + Math.round(d.amount * of(d).chance / 100); } }
      return { months: Object.entries(months).map(([month, m]) => ({ month, ...m })).sort((x, y) => (x.month || "9").localeCompare(y.month || "9")), won: won.length, won_value: value(won) };
    },
    link_person: a => put("parts", null, { deal_id: a.deal, contact_id: a.contact, role: a.role }),
    unlink_person: a => { store.parts = store.parts.filter(p => p.id !== a.id); },
    crm_deals: ({ query }) => {
      const at = d => store.business.stages.find(s => s.id === d.stage), has = { is: (v, x) => v === x, after: (v, x) => v && v > x, before: (v, x) => v && v < x, empty: v => !v, ahead: v => !!v, older: (v, x) => v && v < new Date(Date.now() - x * 864e5).toISOString().slice(0, 10) };
      const all = store.deals.map(named).filter(d => (query.filter?.rules ?? []).every(r => has[r.op]({ outcome: at(d).outcome, pipeline: at(d).pipeline, stuck: at(d).stale_days && (Date.now() - new Date(d.stage_since)) / 864e5 >= at(d).stale_days ? "yes" : "no" }[r.field] ?? d[r.field] ?? "", r.value)));
      return { rows: all.filter(d => JSON.stringify(d).toLowerCase().includes((query.search ?? "").toLowerCase())), next: null };
    },
    contact_card: a => {
      const contact = store.contacts.find(c => c.id === a.id), of = list => store[list].filter(x => x.contact_id === a.id);
      if (!contact) throw "That contact is gone.";
      return structuredClone({ contact, company: company(contact), deals: of("deals"), parts: of("parts").map(named), tasks: of("tasks"), notes: of("notes"), drafts: of("drafts") });
    },
    crm_board: a => store.business.stages.filter(s => s.pipeline === a.pipeline).map(s => { const here = store.deals.filter(d => d.stage === s.id); return structuredClone({ stage: s.id, count: here.length, value: value(here), deals: here.map(named) }); }),
    past_drafts: () => store.drafts.filter(d => !needs(d)).map(named),
    set_business: a => {
      if (!a.name.trim()) throw "Enter the name of your business.";
      const x = templates.find(k => k.id === a.template);
      store.business = { name: a.name, template: a.template, currency: a.currency, pipelines: [{ id: "main", name: "Sales" }], fields: x.fields.map(name => ({ id: `f-${name}`, on: "deal", kind: "text", name, options: [], removed: false })), stages: [...x.stages.map(s => stage(s, "open")), stage(x.won, "won"), stage(x.lost, "lost")] };
    },
    save_contact: a => {
      if (a.input.name?.trim() === "" || (!a.id && !a.input.name)) throw "Enter a name.";
      const { company, ...rest } = a.input;
      let c = company && store.companies.find(x => x.name === company);
      if (company && !c) store.companies.push(c = { id: id(), name: company, domain: "", address: "", phone: "", country: "", tax_id: "", created: now() });
      did(a.id ? `Changed ${store.contacts.find(x => x.id === a.id).name}` : `Added ${rest.name}`);
      return put("contacts", a.id, { ...rest, ...(company === undefined ? {} : { company_id: c?.id ?? null }) }, { more_emails: [], more_phones: [], legal: "", consent: {} });
    },
    add_activity: a => put("activities", null, { ...a.input, at: new Date(a.input.at).toISOString() }),
    deal_timeline: a => commands.contact_timeline(a, "deal_id"),
    contact_timeline: (a, key = "contact_id") => {
      const of = (list, make) => store[list].filter(x => x[key] === a.id).map(make);
      return { next: null, rows: [...of("activities", x => ({ ...x, detail: x.text })), ...of("notes", x => ({ at: x.created, kind: "note", id: x.id, title: "", detail: x.text })), ...of("tasks", x => ({ at: x.created, kind: "task", id: x.id, title: x.title, detail: x.due })),
        ...of("drafts", x => ({ at: x.updated, kind: "draft", id: x.id, title: x.action.subject ?? x.action.title, detail: x.state }))].sort((x, y) => y.at.localeCompare(x.at)) };
    },
    back_up: a => { if (a.passphrase.length < 12) throw "Use a passphrase of at least 12 characters."; return "/home/demo/Downloads/SwytchFlow backup.swytchflow"; },
    add_samples: () => { store.samples = true; put("contacts", null, { name: "Meera Nair", email: "meera.nair@example.com", phone: "", tags: ["Sample"], fields: {}, role: "", source: "" }, { more_emails: [], more_phones: [], legal: "", consent: {} }); did("Added sample data"); },
    clear_samples: () => { store.samples = false; store.contacts = store.contacts.filter(c => !c.tags.includes("Sample")); did("Cleared the sample data"); },
    look_at_import: a => {
      const [words, ...lines] = new TextDecoder().decode(a).split("\n"), chosen = JSON.parse(words), head = lines[0].split(","), rows = lines.slice(1).filter(Boolean).map(l => l.split(","));
      window.chosen = chosen;
      if (!rows.length) throw "There is nothing in that file.";
      const how = chosen.how ?? { columns: head.map(h => ({ Name: "name", Mobile: "phone", Company: "company", "Close date": "closes" })[h] ?? ""), month_first: false, fill: true, tag: "" };
      const problem = how.columns.filter(c => c === "name").length > 1 ? "Two columns go to the same place. Leave one of them out." : "";
      return { sheets: ["Leads", "Old"], sheet: chosen.sheet ?? "Leads", head, sample: head.map((_, i) => rows.map(r => r[i]).filter(Boolean).slice(0, 3)), dates: true, how, rows: rows.length, new: problem ? 0 : rows.length - 1, filled: 1, same: 0, companies: 2, deals: 1, skipped: 0, issues: 1,
        issues_named: [{ row: 3, column: "Mobile", value: "9.19877E+11", why: "That phone number does not look right." }], problem };
    },
    import_records: a => { const [words] = new TextDecoder().decode(a).split("\n"); window.chosen = JSON.parse(words); did("Imported 3 rows from leads.csv"); return {}; },
    save_report: () => "/home/demo/Downloads/SwytchFlow import report.csv",
    export_list: () => "/home/demo/Downloads/SwytchFlow contacts.csv",
    export_all: () => "/home/demo/Downloads/SwytchFlow export.zip",
    restore_backup: a => { window.restored = new TextDecoder().decode(a); },
    save_stages: a => { store.business.stages = a.stages.map(s => ({ ...s, id: s.id ?? id(), pipeline: a.pipeline })); for (const d of store.deals) d.stage = a.moves[d.stage] ?? d.stage; },
    save_pipeline: a => { const p = { id: id(), name: a.name }; store.business.stages.push(...store.business.stages.map(s => ({ ...s, id: id(), pipeline: p.id }))); store.business.pipelines.push(p); },
    save_field: a => { const f = store.business.fields.find(x => x.id === a.id); if (f) return Object.assign(f, a.input); store.business.fields.push({ id: id(), on: a.on, kind: a.kind, removed: false, options: [], ...a.input }); },
    save_company: a => { did(a.id ? "Changed a company" : `Added ${a.input.name}`); return put("companies", a.id, a.input); },
    save_deal: a => {
      const input = { ...a.input };
      if ("amount" in input) input.amount = input.amount ? Math.round(Number(input.amount) * 100) : null;
      const was = store.deals.find(d => d.id === a.id);
      did(!was ? `Added ${input.title}` : input.stage && input.stage !== was.stage ? `Moved ${was.title}` : `Changed ${was.title}`);
      if (was && input.fields) input.fields = { ...was.fields, ...input.fields };
      return put("deals", a.id, input, { stage_since: new Date(Date.now() - 3 * 864e5).toISOString(), closes: "", lost_reason: "", fields: {} });
    },
    add_task: a => { did(`Added task ${a.input.title}`); return put("tasks", null, { contact_id: store.deals.find(d => d.id === a.input.deal_id)?.contact_id ?? null, deal_id: null, ...a.input }, { done: false, time: "", kind: "", important: false, note: "", repeats: "" }); },
    finish_task: a => { did("Finished a task"); return put("tasks", a.id, { done: a.done }); },
    add_note: a => put("notes", null, { contact_id: a.contactId, deal_id: a.dealId, text: a.text }),
    delete_contact: a => { store.contacts = store.contacts.filter(c => c.id !== a.id); },
    crm_history: a => store.history.slice(0, a.limit),
    undo_change: a => { store.history.find(x => x.seq === a.seq).undone = true; return "Undone."; },
    draft_email: a => put("drafts", null, { contact_id: a.contactId, deal_id: a.dealId, by: "person", state: "waiting", note: "", hash: "h1", action: { kind: "email", to: store.contacts.find(c => c.id === a.contactId).email, subject: a.subject, body: a.body, marketing: a.marketing } }),
    edit_draft: a => put("drafts", a.id, { action: a.action, hash: "h2" }),
    renew_draft: a => put("drafts", a.id, { state: "waiting" }),
    reject_draft: a => put("drafts", a.id, { state: "rejected" }),
    settle_draft: a => put("drafts", a.id, { state: a.wentOut ? "sent" : "waiting" }),
    approve_draft: a => { if (store.drafts.find(d => d.id === a.id).hash !== a.seen) throw "This draft changed after you opened it. Read it again."; throw "Gmail is not connected yet."; },
    install_swytchcode: () => { if (window.offlineInstall) throw "offline"; window.noTool = false; },
    swytchcode_login: () => ({ manual: null }),
    swytchcode_session: () => null,
    settings_info: () => ({ data_dir: "/home/demo/.local/share/swytchflow", version: "0.1.0" }),
    swytchcode_usage: () => ({ month: "2026-12", used: 0, limit: null, here: 0, plan: null, reached: false }),
    updates_offered: () => false, readiness: () => ({ agent: store.agent === "hermes" ? "running" : "off" }),
    hermes_status: () => ({ installed: true, running: true, gemini: false, signed_in: "hermes", sandbox: { state: "sandboxed" } }),
    assistant_programs: () => ["hermes", "zeroclaw", "codex"],
    agent_key_status: () => true, assistant_cli: () => [true, true], agent_port_open: () => true,
    chat_list: () => [], chat_open: () => null, chat_note: () => "c1",
    agent_chat: a => {
      const who = store.contacts[0];
      put("drafts", null, { contact_id: who.id, deal_id: null, by: "agent", state: "waiting", note: "", hash: "h9", action: { kind: "meeting", with: who.email, title: "Kick-off call", starts: "2026-12-30T15:00:00+05:30", minutes: 30 } });
      return { chat: "c1", reply: `I wrote an invitation for ${who.name}. It is waiting for your approval.`, keys_removed: false, took_ms: 4200, trace: [{ kind: "tool", id: "1", text: "Drafted a meeting", tool: "draft_meeting", status: "completed", outcome: "waiting for approval", ms: 40 }] };
    },
  };
  window.fire = (event, payload = null) => { for (const h of listeners[event] ?? []) window[`_${h}`]({ event, payload, id: 0 }); };
  window.__TAURI_INTERNALS__ = {
    transformCallback: fn => { const n = ++ids; window[`_${n}`] = fn; return n; },
    async invoke(cmd, args = {}) {
      if (cmd === "plugin:event|listen") { (listeners[args.event] ??= []).push(args.handler); return 1; }
      if (cmd.startsWith("plugin:")) return null;
      calls.push([cmd, args]);
      if (!commands[cmd]) throw `no such command: ${cmd}`;
      const got = commands[cmd](args);
      sessionStorage.setItem("db", JSON.stringify(store));
      return got ?? null;
    },
  };
}

(async () => {
  const server = http.createServer((req, res) => {
    if (req.url === "/favicon.ico") { res.writeHead(204); return res.end(); }
    const file = path.join(UI, req.url === "/" ? "index.html" : decodeURIComponent(req.url.split("?")[0]));
    if (!file.startsWith(UI) || !fs.existsSync(file)) { res.writeHead(404); return res.end(); }
    res.writeHead(200, { "Content-Type": TYPES[path.extname(file)] ?? "application/octet-stream", "Content-Security-Policy": CSP });
    fs.createReadStream(file).pipe(res);
  }).listen(0, "127.0.0.1");
  await new Promise(r => server.once("listening", r));
  const browser = await chromium.launch();
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1280, height: 800 }, hasTouch: true, deviceScaleFactor: SHOTS ? 2 : 1 });
  page.setDefaultTimeout(5000);
  require.main.page = page;
  const problems = [];
  process.on("exit", code => { if (code) console.error(problems); });
  page.on("pageerror", e => problems.push(String(e)));
  page.on("console", m => { if (["error", "warning"].includes(m.type())) problems.push(m.text()); });
  await page.addInitScript(backend);
  await page.addInitScript({ path: path.join(__dirname, "vendor/axe-core/axe.min.js") });
  const shot = async name => {
    // A page may scroll down, never sideways.
    const wide = await page.evaluate(() => Math.max(...[document.documentElement, document.querySelector("#main"), document.querySelector("#dock")].map(x => x.scrollWidth - x.clientWidth)));
    const who = wide && await page.evaluate(() => [...document.querySelectorAll("body *")].filter(x => x.getBoundingClientRect().right > document.documentElement.clientWidth + 1 && !x.closest(".board, .scroller")).slice(0, 3).map(x => x.outerHTML.slice(0, 200)).join("\n"));
    assert.equal(wide, 0, `${name} is wider than the window: ${who}`);
    // Every page is checked in both themes.
    for (const theme of ["light", "dark"]) {
    await page.evaluate(x => window.theme.set(x), theme);
    await page.waitForTimeout(150);  // row colours fade
    const found = await page.evaluate(() => axe.run(document, { runOnly: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] }).then(r => r.violations.map(v => `${v.id}: ${v.nodes[0].html}`)));
    assert.deepEqual(found, [], `${name} (${theme}) has accessibility problems`);
    if (SHOTS) await page.screenshot({ path: path.join(SHOTS, `${name}-${theme}.png`) });
    }
  };
  const click = (name, exact = true) => page.locator("#main").getByRole("button", { name, exact }).first().click();
  const nav = name => page.locator(`#nav button[data-go=${name.toLowerCase()}]`).click();
  const dialog = page.locator("dialog");
  const text = () => page.locator("#main").innerText();
  const see = (what, where = page.locator("#main")) => where.getByText(what).first().waitFor();
  const last = cmd => page.evaluate(c => window.calls.filter(x => x[0] === c).at(-1)?.[1], cmd);

  const base = `http://127.0.0.1:${server.address().port}/`;
  // Linux WebKit can report a system locale that Intl.Locale rejects.
  await page.addInitScript(() => {
    const language = new URLSearchParams(location.search).get("language");
    if (language) Object.defineProperty(navigator, "language", { value: language });
  });
  for (const [language, currency] of [["C", "USD"], ["en-IN", "INR"], ["en-GB", "GBP"]]) {
    await page.goto(base + "index.html?language=" + language);
    await see("Tell us about your business");
    assert.equal(await page.getByLabel("Currency").inputValue(), currency);
  }
  await page.goto(base);
  await see("Tell us about your business");
  await click("Open SwytchFlow");
  await see("Enter the name of your business.");
  await page.getByLabel("Business name").fill("Northlight Studio");
  await page.getByLabel("Type of business").selectOption("agency");
  assert.equal(await page.getByLabel("Currency").inputValue(), "USD", "the money of the country this computer is set to");
  await page.getByLabel("Currency").selectOption("INR");
  await shot("1-business");
  await click("Open SwytchFlow");
  // The first choice. Sample people come and go without a trace.
  await see("How do you want to start?");
  await shot("1-begin");
  await click("Look around first", false);
  await see("These are made-up people to try things with.");
  await see("Get set up");
  await shot("1-sample");
  await click("Clear sample data");
  await dialog.getByRole("button", { name: "Clear sample data" }).click();
  await see("Add your first contact");
  await see("0 of 5 done");
  await click("Hide");
  await page.waitForFunction(() => !document.querySelector(".steplist"));

  for (const [name, company, email] of [["Asha Rao", "Kaveri Foods", "asha@example.com"], ["Tom Reed", "Reed & Co", "tom@example.org"], ["<b>Priya</b> Shah", "", ""]]) {
    await nav("Contacts");
    await click("Add contact");
    await dialog.getByLabel("Name", { exact: true }).fill(name);
    await dialog.getByLabel("Email").fill(email);
    await dialog.getByLabel("Company").fill(company);
    await dialog.getByRole("button", { name: "Add contact" }).click();
    await page.getByRole("heading", { name, exact: true }).waitFor();  // markup in a name stays text
  }
  assert.ok(await page.getByRole("button", { name: "Write email" }).isDisabled(), "no address, no email");

  const amounts = [["Website redesign", "250000", "proposal_sent"], ["Product photos", "80000.50", "enquiry"], ["Monthly retainer", "40000", "negotiation"]];
  for (const [title, amount, stage] of amounts) {
    await nav("Deals");
    await click("Add Project");
    await dialog.getByLabel("What is it for?").fill(title);
    if (title === "Website redesign") { await dialog.getByRole("button", { name: "Add", exact: true }).click(); await see("Choose a contact from the list.", dialog); }
    await dialog.getByLabel("Contact", { exact: true }).fill("asha");
    await dialog.getByRole("option", { name: /Asha Rao/ }).waitFor();
    await page.keyboard.press("Enter");
    await dialog.getByLabel("Amount").fill(amount);
    await dialog.getByLabel("Step").selectOption(stage);
    await dialog.getByRole("button", { name: "Add", exact: true }).click();
    await page.getByRole("button", { name: title, exact: true }).waitFor();
  }
  await see("₹3,70,000.50 open");
  await shot("2-deals");
  // A deal moves with the keyboard, the mouse or a finger. Afterwards the keyboard is still on it.
  const col = name => page.locator(".col", { hasText: name }), menu = page.locator(".menu"), deal = (title, where = page) => where.getByRole("button", { name: title, exact: true });
  await page.getByRole("button", { name: "Move Product photos" }).press("Enter");
  await page.keyboard.press("ArrowUp");
  assert.equal(await page.evaluate(() => document.activeElement.innerText), "Lost", "the arrows go round in the menu");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await deal("Product photos", col("Discovery call")).waitFor();
  assert.deepEqual((await last("save_deal")).input, { stage: "discovery_call" });
  await page.waitForFunction(() => document.activeElement.getAttribute("aria-label") === "Move Product photos");
  await see("Moved Product photos", page.locator("#live"));
  await page.locator(".dealcard", { hasText: "Product photos" }).dragTo(col("Proposal sent"));
  await deal("Product photos", col("Proposal sent")).waitFor();
  assert.match(await col("Proposal sent").innerText(), /₹3,30,000\.50/, "the total follows");
  await page.getByRole("button", { name: "Move Product photos" }).tap();
  await menu.getByRole("button", { name: "Signed" }).tap();
  await page.locator(".col.won small", { hasText: "1" }).waitFor();
  await page.locator(".col.won button").click();
  await deal("Product photos", page.locator(".col.won")).waitFor();
  await click("Cards");
  await dialog.getByLabel("Should close on").check();
  await dialog.getByRole("button", { name: "Show", exact: true }).click();
  // The page of one deal.
  await click("Website redesign");
  await page.getByRole("heading", { name: "Website redesign", exact: true }).waitFor();
  await see("Nothing is planned");
  await click("Edit Should close on");
  await page.getByLabel("Should close on", { exact: true }).fill("2026-11-20");
  await page.keyboard.press("Enter");
  await see(/^It should have closed on/);
  assert.deepEqual((await last("save_deal")).input, { closes: "2026-11-20" });
  await page.getByPlaceholder("What needs doing?").fill("Ask about the logo");
  await click("Add");
  await see("Ask about the logo");
  await page.getByPlaceholder("Write a note").fill("They want a shop too.");
  await click("Save note");
  await see("They want a shop too.");
  await shot("2-deal");
  await click("Lost");
  await dialog.getByLabel("Why it was lost").selectOption({ label: "Price" });
  await dialog.getByLabel("More about it").fill("20% over budget");
  await shot("2-lost");
  await dialog.getByRole("button", { name: "Mark as lost" }).click();
  await see("Lost: Price: 20% over budget.");
  await click("Proposal sent");
  await see(/^It should have closed on/);
  // The list and the forecast.
  await nav("Deals");
  await click("Forecast");
  await see("November 2026");
  await see(/^These steps have no chance to win/);
  await click("Set the chances");
  await dialog.getByLabel("Chance to win in Proposal sent, in percent").fill("40");
  await dialog.getByLabel("Chance to win in Negotiation, in percent").fill("75");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("₹1,00,000");
  assert.equal(await page.getByText(/^These steps have no chance/).count(), 0);
  await shot("2-forecast");
  await click("November 2026");
  await page.waitForFunction(() => document.querySelectorAll("tbody tr").length === 1);
  assert.deepEqual((await last("crm_deals")).query.filter.rules.slice(2), [{ field: "closes", op: "after", value: "2026-10-31" }, { field: "closes", op: "before", value: "2026-12-01" }]);
  await page.getByRole("button", { name: "All", exact: true }).click();
  await page.waitForFunction(() => document.querySelectorAll("tbody tr").length === 3);
  await click("Edit Amount of Monthly retainer");
  await page.getByLabel("Amount of Monthly retainer").fill("45000");
  await page.keyboard.press("Enter");
  await see("₹45,000");
  assert.deepEqual((await last("save_deal")).input, { amount: "45000" });
  await shot("2-deal-list");
  await click("Quick look at Monthly retainer");
  await see("Nothing is planned", page.locator("#dock"));
  await page.locator("#dock").getByRole("button", { name: "Close the panel" }).click();
  await click("Board");
  await page.locator(".board").waitFor();
  await shot("2-board");

  await nav("Contacts");
  await page.getByLabel("Search contacts").fill("kaveri");
  await page.waitForFunction(() => document.querySelectorAll("tbody tr").length === 1);
  // A change from outside waits while someone types, then shows.
  await page.evaluate(() => window.fire("crm-changed"));
  assert.equal(await page.getByLabel("Search contacts").inputValue(), "kaveri");
  await page.getByLabel("Search contacts").fill("");
  await page.waitForFunction(() => document.querySelectorAll("tbody tr").length === 3);
  await click("Name");
  await page.waitForFunction(() => document.querySelector("tbody tr").innerText.includes("Priya"));
  await click("Name");
  await page.waitForFunction(() => document.querySelector("tbody tr").innerText.includes("Tom"));
  await page.locator("th[aria-sort=descending]", { hasText: "Name" }).waitFor();
  // The keyboard goes from the search box down the names, and the eye shows a record beside the list.
  await page.getByLabel("Search contacts").press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  assert.match(await page.evaluate(() => document.activeElement.innerText), /Asha/);
  await click("Quick look at Asha Rao");
  await see("Ask about the logo", page.locator("#dock"));
  await shot("3-list");
  // A list that can't be read says so, and can be asked again.
  await page.evaluate(() => { window.broken = true; });
  await page.getByLabel("Search contacts").fill("a");
  await see("The disk is full.");
  await page.evaluate(() => { window.broken = false; });
  await click("Try again");
  await page.locator("#dock").getByRole("button", { name: "Open the full page" }).last().click();
  await click("Edit");
  await dialog.getByLabel("Other emails").fill("asha@home.example, a.rao@example.com");
  await dialog.getByLabel("Marketing emails").selectOption("given");
  await dialog.getByLabel("How they said it").fill("Form on the website");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("asha@home.example, a.rao@example.com");
  assert.deepEqual((await last("save_contact")).input.consent, { state: "given", source: "Form on the website", day: "" });
  await click("Edit Website");
  await page.getByLabel("Website", { exact: true }).fill("kaveri.example");
  await page.keyboard.press("Enter");
  await see("kaveri.example");
  // A detail is changed where it stands, and the message offers to take it back.
  await click("Edit Role");
  await page.getByLabel("Role", { exact: true }).fill("Buyer");
  await page.keyboard.press("Escape");
  await click("Edit Role");
  await page.getByLabel("Role", { exact: true }).fill("Owner");
  await page.keyboard.press("Enter");
  await see("Owner, Kaveri Foods");
  assert.deepEqual((await last("save_contact")).input, { role: "Owner" });
  await page.locator("#live").getByRole("button", { name: "Undo" }).click();
  await see("Undone.", page.locator("#live"));
  await page.getByPlaceholder("Write a note").fill("Wants the new site before Holi.");
  await click("Save note");
  await see("Wants the new site before Holi.");
  await click("Log a call or meeting");
  await dialog.getByLabel("What was it about?").fill("Colours of the new site");
  await dialog.getByLabel("When").fill("2026-12-20T15:30");
  await dialog.getByLabel("Minutes").fill("20");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("Colours of the new site");
  assert.match((await last("add_activity")).input.at, /^2026-12-20T15:30:00[+-]\d\d:\d\d$/);
  await page.getByPlaceholder("What needs doing?").fill("Send the revised quote");
  await page.getByLabel("Due date").focus();
  await page.getByLabel("Due date").fill("2026-12-01");
  await click("Add");
  await see(/^Late/);
  await click("Write email");
  await dialog.getByLabel("Subject").fill("Your revised quote");
  await dialog.getByLabel("Message").fill("Hi Asha,\n\nThe revised quote is ready. Shall we talk tomorrow?\n\nNorthlight Studio");
  await dialog.getByRole("button", { name: "Save draft" }).click();
  await see("Waiting for you");
  await shot("3-contact");

  // Views, filters, columns, and several contacts at once.
  await nav("Contacts");
  const rowsAre = n => page.waitForFunction(x => document.querySelectorAll("tbody tr").length === x, n);
  await page.getByRole("button", { name: "Quiet for 14 days" }).click();
  await see("Nothing matches.");
  assert.deepEqual((await last("crm_contacts")).query.filter.rules[0], { field: "last_touch", op: "older", value: "14" });
  await page.getByRole("button", { name: "All", exact: true }).click();
  await rowsAre(3);
  await click("Filter");
  await dialog.getByLabel("What rule 1 is about").selectOption({ label: "Company" });
  await dialog.getByLabel("Value of rule 1").fill("reed");
  await dialog.getByRole("button", { name: "Add a rule" }).click();
  await dialog.getByLabel("What rule 2 is about").selectOption({ label: "Last contact" });
  await dialog.getByLabel("How rule 2 compares").selectOption({ label: "in the last (days)" });
  await dialog.getByLabel("Value of rule 2").fill("7");
  await shot("3-filter");
  await dialog.getByRole("button", { name: "Show", exact: true }).click();
  await rowsAre(1);
  await click("Columns");
  await dialog.getByLabel("Role").check();
  await dialog.getByRole("button", { name: "Show", exact: true }).click();
  await page.locator("th", { hasText: "Role" }).waitFor();
  await click("Save view");
  await dialog.getByLabel("Name of the view").fill("Reed people");
  await dialog.getByRole("button", { name: "Save" }).click();
  await page.getByRole("button", { name: "Reed people", pressed: true }).waitFor();
  await page.getByRole("button", { name: "All", exact: true }).click();
  await rowsAre(3);
  await page.getByRole("button", { name: "Reed people" }).click();
  await rowsAre(1);
  await page.locator("th", { hasText: "Role" }).waitFor();
  await click("Views");
  await page.locator(".menu").getByRole("button", { name: "Remove Reed people" }).click();
  await dialog.getByRole("button", { name: "Remove view" }).click();
  await rowsAre(3);
  await page.getByLabel("Tick Asha Rao").check();
  assert.equal(await page.locator(".chosen").getByRole("button", { name: "Merge" }).count(), 0, "one contact can't be merged");
  await page.getByLabel("Tick Tom Reed").check();
  await shot("3-ticked");
  await page.locator(".chosen").getByRole("button", { name: "Change" }).click();
  await dialog.getByLabel("Add tags").fill("diwali, vip");
  await dialog.getByRole("button", { name: "Change", exact: true }).click();
  await see("Changed 2 contacts", page.locator("#live"));
  assert.deepEqual((await last("update_contacts")).input, { add_tags: ["diwali", "vip"], remove_tags: [], source: null, company: null, do_not_contact: null, fields: {} });
  // The same person saved twice becomes one.
  await click("Add contact");
  for (const [label, value] of [["Name", "Thomas Reed"], ["Phone", "555 0100 200"], ["Email", "thomas@example.org"]]) await dialog.getByLabel(label, { exact: true }).fill(value);
  await dialog.getByRole("button", { name: "Add contact" }).click();
  await page.getByRole("heading", { name: "Thomas Reed" }).waitFor();
  await nav("Contacts");
  await click("Tom Reed", false);
  await click("Edit Phone");
  await page.getByLabel("Phone", { exact: true }).fill("555 0100 200");
  await page.keyboard.press("Enter");
  await see("555 0100 200");
  await nav("Contacts");
  await click("Find duplicates");
  await see("Same phone number");
  await shot("3-duplicates");
  await click("Compare", false);
  await dialog.getByLabel("thomas@example.org").check();
  await shot("3-merge");
  await dialog.getByRole("button", { name: "Merge" }).click();
  await page.getByRole("heading", { name: "Tom Reed", exact: true }).waitFor();
  assert.deepEqual((await last("merge_contacts")).take, ["email"]);
  await nav("Companies");
  await see("2 companies");
  await shot("3-companies");
  await click("Quick look at Kaveri Foods");
  await see("Asha Rao", page.locator("#dock"));
  await page.locator("#dock").getByRole("button", { name: "Open the full page" }).last().click();
  await page.getByRole("heading", { name: "Kaveri Foods", exact: true }).waitFor();
  await shot("3-company");
  // Who else is on a deal.
  await click("Website redesign");
  await click("Add a person");
  await dialog.getByLabel("Contact", { exact: true }).fill("tom");
  await dialog.getByRole("option", { name: /Tom Reed/ }).click();
  await dialog.getByLabel("What they do here").fill("Signs");
  await dialog.getByRole("button", { name: "Add a person" }).click();
  await see("Signs");

  await nav("Settings");
  await click("Assistant");
  await page.locator("#main").getByRole("button", { name: "Assistant" }).click();
  await page.getByLabel("Assistant", { exact: true }).locator("select").or(page.locator("select[aria-label=Assistant]")).first().selectOption("hermes");
  await see("Use existing Hermes?", dialog);
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await page.locator("select[aria-label=Assistant]").first().selectOption("hermes");
  await dialog.getByRole("button", { name: "Use existing installation" }).click();
  await see("ZeroClaw, Codex");
  await see("Runs without access to your files or keys");
  await shot("4-settings");
  await nav("Assistant");
  await see("What should I do?");
  const messageBox = page.getByLabel("Message the assistant");
  await messageBox.fill("Keep my draft when I switch");
  await click("Go agentic");
  assert.equal(await messageBox.inputValue(), "Keep my draft when I switch");
  await click("Back to manual");
  assert.equal(await messageBox.inputValue(), "Keep my draft when I switch");
  await page.locator("#main .usage button").click();
  await see("Remaining allowance unavailable");
  await page.keyboard.press("Escape");
  await see("Go agentic");
  await page.getByLabel("Message the assistant").fill("Invite Asha to a kick-off call tomorrow at 3");
  await click("Send");
  await see("I wrote an invitation for Asha Rao.");
  await click("Go agentic");
  await see("I wrote an invitation for Asha Rao.");
  await shot("5-agentic");
  await page.keyboard.press("Escape");
  await see("Go agentic");
  await shot("5-assistant");

  await nav("Approvals");
  await page.locator(".queued", { hasText: "Kick-off call" }).click();
  await see("Written by the assistant");
  await see("(UTC+05:30)");
  await see("exactly this invitation goes to asha@example.com");
  await shot("6-approvals");
  await page.locator(".queued", { hasText: "Your revised quote" }).click();
  const mail = page.locator(".reader", { hasText: "Your revised quote" });
  await mail.getByRole("button", { name: "Edit" }).click();
  await dialog.getByLabel("Subject").fill("Your new quote");
  await dialog.getByRole("button", { name: "Save" }).click();
  const edited = page.locator(".reader", { hasText: "Your new quote" });
  await edited.getByRole("button", { name: "Approve and send" }).click();
  await see("Gmail is not connected yet.", edited);
  assert.equal((await last("approve_draft")).seen, "h2", "approves what is on the screen");
  await edited.getByRole("button", { name: "Reject" }).click();
  await see("Earlier");

  await nav("Today");
  await see("1 draft is waiting for your approval");
  await shot("7-today");
  await click("Undo", false);
  await dialog.getByRole("button", { name: "Undo", exact: true }).click();
  await see("Undone");
  // Tasks: more than a line, put off from their row, and grouped by what is late.
  await page.getByPlaceholder("What needs doing?").fill("Call Asha about the shop");
  await click("More");
  assert.equal(await dialog.getByLabel("What needs doing?").inputValue(), "Call Asha about the shop");
  const noon = await page.evaluate(() => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; });
  await dialog.getByLabel("Due date").fill(noon);
  await dialog.getByLabel("Time", { exact: true }).fill("09:00");
  await dialog.getByLabel("Comes back").selectOption({ label: "Every week" });
  await dialog.getByLabel("Sort of work").selectOption({ label: "Call" });
  await dialog.getByLabel("This one matters most").check();
  await shot("7-task");
  await dialog.getByRole("button", { name: "Add", exact: true }).click();
  await see("Today (1)");
  await see("Late (1)");
  assert.deepEqual((await last("add_task")).input, { title: "Call Asha about the shop", due: noon, time: "09:00", repeats: "week", kind: "call", important: true, note: "" });
  await click("Put off: Send the revised quote");
  await menu.getByRole("button", { name: "Tomorrow" }).click();
  await see("Moved Send the revised quote", page.locator("#live"));
  await see("Coming up (1)");
  await shot("7-today-tasks");
  await click("Call Asha about the shop");
  await see(/^A new day or time moves only this one/, dialog);
  await dialog.getByLabel("Time", { exact: true }).fill("09:30");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see(/09:30/);
  assert.deepEqual((await last("change_task")).change, { time: "09:30" }, "only what changed is sent");
  // The calendar: a week, a free slot, a drag, a month and one day.
  await click("See the calendar");
  const cal = page.locator(".cal"), ev = name => page.locator(".ev", { hasText: name });
  await ev("Call Asha about the shop").waitFor();
  await shot("7-calendar-week");
  const todays = page.locator(".daycol.now"), spot = async h => { const b = await todays.boundingBox(); return [b.x + b.width / 2, b.y + h * 48 + 6]; };
  await cal.evaluate(c => { c.scrollTop = 8 * 48; });
  await page.mouse.click(...await spot(14));
  await menu.getByRole("button", { name: "Invite someone to a meeting" }).click();
  await dialog.getByLabel("Contact", { exact: true }).fill("asha");
  await dialog.getByRole("option", { name: /Asha Rao/ }).click();
  await dialog.getByLabel("What is it about?").fill("Site visit");
  await dialog.getByRole("button", { name: "Save draft" }).click();
  await ev("Site visit").waitFor();
  assert.match((await last("draft_meeting")).starts, new RegExp(`^${noon}T14:00:00[+-]`));
  // The new grid goes back to where the page was scrolled one frame later; measure after that.
  await page.waitForFunction(() => document.querySelector(".cal").scrollTop > 0);
  const box = await ev("Call Asha about the shop").boundingBox();
  await page.mouse.move(box.x + 20, box.y + 4);
  await page.mouse.down();
  await page.mouse.move(box.x + 24, box.y + 40, { steps: 4 });
  await page.mouse.move(box.x + 20, box.y + 4 + 96, { steps: 4 });
  await page.mouse.up();
  await see("Moved Call Asha about the shop", page.locator("#live"));
  assert.deepEqual((await last("change_task")).change, { due: noon, time: "11:30" });
  await click("Month");
  await ev("Site visit").waitFor();
  await shot("7-calendar-month");
  await click("Day");
  await ev("Site visit").waitFor();
  await shot("7-calendar-day");
  await click("The next day");
  await ev("Send the revised quote").waitFor();
  // The bell holds what was due.
  await page.locator("#top").getByRole("button", { name: "Reminders, 1 new" }).click();
  await see("Call Asha about the shop", page.locator("#dock"));
  await shot("7-bell");
  await page.locator("#top").getByRole("button", { name: "Reminders", exact: true }).waitFor();
  await page.locator("#dock").getByRole("button", { name: "When to remind me" }).click();
  await page.locator("#set-title", { hasText: "Reminders" }).waitFor();
  assert.equal(await page.getByRole("switch", { name: "Show the title" }).isChecked(), false, "private until asked");
  await page.getByRole("switch", { name: "Quiet hours" }).click();
  await page.getByLabel("Quiet from").fill("20:00");
  await page.waitForFunction(() => window.calls.some(c => c[0] === "save_reminders" && c[1].reminders.quiet && c[1].reminders.quiet_from === "20:00"));
  await page.locator("#dock").getByRole("button", { name: "Close the panel" }).click();
  await shot("8-reminders");
  for (const tab of ["Business", "Swytchcode", "Data and privacy", "This computer"]) {
    await nav("Settings");
    await page.locator(".setnav").getByRole("button", { name: tab }).click();
    await page.locator("#set-title", { hasText: tab }).waitFor();
    await page.locator(".line").first().waitFor();
    await shot(`8-${tab.toLowerCase().replaceAll(" ", "-")}`);
  }
  await nav("Settings");
  await page.locator(".setnav").getByRole("button", { name: "Data and privacy" }).click();
  await click("Make a backup");
  await dialog.getByLabel("Passphrase", { exact: true }).fill("nine purple kites");
  await dialog.getByLabel("The same passphrase again").fill("nine purple kite");
  await dialog.getByRole("button", { name: "Make a backup" }).click();
  await see("The two passphrases are not the same.", dialog);
  await dialog.getByLabel("The same passphrase again").fill("nine purple kites");
  await dialog.getByRole("button", { name: "Make a backup" }).click();
  await see("/home/demo/Downloads/SwytchFlow backup.swytchflow", dialog);
  await dialog.getByRole("button", { name: "Close" }).last().click();
  await click("Restore a backup");
  await dialog.getByLabel("Backup file").setInputFiles({ name: "b.swytchflow", mimeType: "application/octet-stream", buffer: Buffer.from("file") });
  await dialog.getByLabel("Passphrase", { exact: true }).fill("nine purple kites");
  await dialog.getByRole("button", { name: "Replace my records" }).click();
  await page.waitForFunction(() => window.restored === "nine purple kites\nfile");
  await nav("Settings");
  await page.locator(".setnav").getByRole("button", { name: "Business" }).click();
  await click("Change steps");
  await dialog.getByLabel("Name of step 1").fill("Lead");
  await dialog.getByLabel("Days until a deal is stuck in Negotiation").fill("2");
  await dialog.getByRole("button", { name: "Remove Discovery call" }).click();
  await dialog.getByLabel("Deals in Discovery call go to").selectOption({ label: "Lead" });
  await dialog.getByRole("button", { name: "Move Negotiation up" }).click();
  await shot("8-steps");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("Lead → Negotiation → Proposal sent → Signed → Lost");
  assert.deepEqual((await last("save_stages")).moves, { discovery_call: "enquiry" });
  await page.getByRole("group", { name: "Extra fields on deals" }).getByRole("button").click();
  await dialog.getByRole("button", { name: "Add field" }).click();
  await dialog.getByLabel("Name", { exact: true }).fill("Handover");
  await dialog.getByLabel("What it holds").selectOption("date");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("Service, Handover");
  await click("Add pipeline");
  await dialog.getByLabel("Name", { exact: true }).fill("Renewals");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("Renewals");
  await nav("Deals");
  await see(/^Stuck: 3 days/);
  await nav("Today");
  await see("Going cold");
  await click("Plan a step");
  assert.equal(await dialog.getByLabel("What needs doing?").inputValue(), "Follow up: Monthly retainer");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await shot("8-today-cold");
  await click("Write my brief");
  await page.waitForFunction(() => window.calls.some(c => c[0] === "agent_chat" && c[1].text.startsWith("Write my morning brief") && c[1].chat === null));
  await page.locator("#dock").getByRole("button", { name: "Close the panel" }).click();
  await nav("Deals");
  await page.getByLabel("Pipeline", { exact: true }).selectOption({ label: "Renewals" });
  await page.waitForFunction(() => !document.querySelector(".dealcard"));
  await page.getByLabel("Pipeline", { exact: true }).selectOption({ label: "Sales" });
  await page.getByRole("button", { name: "Move Monthly retainer" }).click();
  await menu.getByRole("button", { name: "To Renewals" }).click();
  await see("Moved Monthly retainer", page.locator("#live"));
  await page.getByLabel("Pipeline", { exact: true }).selectOption({ label: "Renewals" });
  await deal("Monthly retainer", col("Lead")).waitFor();
  // A list comes in: every choice asks again, and nothing is saved before the button.
  await nav("Contacts");
  await click("Import");
  await see("Drop your file here");
  await shot("8-import");
  const list = { name: "leads.csv", mimeType: "text/csv", buffer: Buffer.from("Name,Mobile,Company,Close date,Shoe size\nआशा राव,98765 43210,Rao Foods,03/04/2027,38\nBen Lee,9.19877E+11,Lee Ltd,,\nCara,020 7946 0000,,,41\n") };
  const picker = page.locator("#main input[type=file]");
  await picker.setInputFiles({ ...list, name: "empty.csv", buffer: Buffer.from("Name\n") });
  await see("There is nothing in that file.");
  await picker.setInputFiles(list);
  await see("What will happen");
  await see("1 column with something in it is left out. Check the grey one.");
  await shot("8-import-review");
  await page.getByLabel("Where Shoe size goes").selectOption("name");
  await see("Two columns go to the same place.");
  assert.ok(await page.getByRole("button", { name: "Import 3 rows" }).isDisabled());
  await page.getByLabel("Where Shoe size goes").focus();
  await page.getByLabel("Where Shoe size goes").selectOption("new");
  await see("Every column that has something in it is used.");
  assert.equal(await page.evaluate(() => document.activeElement.getAttribute("aria-label")), "Where Shoe size goes", "the keyboard stays on the column");
  await page.getByLabel("Dates like 03/04/2026").selectOption("month");
  await page.waitForFunction(() => window.chosen.how?.month_first);
  await click("Save this list");
  await see("SwytchFlow import report.csv", page.locator("#live"));
  await page.getByLabel("Tag for everybody in the file").fill("Fair");
  await click("Import 3 rows");
  await see("Imported 3 rows from leads.csv", page.locator("#live"));
  assert.deepEqual(await page.evaluate(() => window.chosen), { name: "leads.csv", sheet: "Leads", how: { columns: ["name", "phone", "company", "closes", "new"], month_first: true, fill: true, tag: "Fair" } });
  await click("Views");
  await menu.getByRole("button", { name: "Export this list for Excel" }).click();
  await shot("8-export");
  await dialog.getByRole("button", { name: "Save the file" }).click();
  await see("SwytchFlow contacts.csv", dialog);
  await dialog.getByRole("button", { name: "Close" }).last().click();
  assert.equal((await last("export_list")).on, "contact");
  await nav("Apps");
  await see("Swytchcode passes it on");
  await see("Razorpay");
  await see("Salesforce");
  await see("SAP S/4HANA");
  await shot("8-apps");
  for (const name of ["Salesforce", "SAP S/4HANA"]) {
    await click("Import contacts from " + name);
    await see("HasOptedOutOfEmail");
    await see("OrganizationBPName1");
    await nav("Apps");
  }
  await click("Set up Swytchcode");
  const accountTab = page.locator(".setnav").getByRole("button", { name: "Swytchcode" });
  await click("Use existing Swytchcode");
  await see("Found swy 2.28.5", page.locator("#main"));
  assert.equal(await last("install_swytchcode"), undefined);
  await click("Sign in with browser");
  await see("Finish signing in");
  await click("Cancel");
  await see("Sign in to Swytchcode");
  await page.evaluate(() => { window.noTool = true; window.offlineInstall = true; });
  await click("Cancel");
  await accountTab.click();
  await click("Set up Swytchcode");
  await shot("8-missing-tool");
  await click("Install Swytchcode");
  await see("Setup failed.");
  await page.evaluate(() => { window.offlineInstall = false; });
  await click("Install Swytchcode");
  await see("Sign in to Swytchcode");
  await click("Cancel");
  await page.keyboard.press("Alt+6");
  await page.locator(".board").waitFor();

  // One search reaches a contact, a deal and a page.
  await page.keyboard.press("Control+k");
  await page.keyboard.type("asha");
  await dialog.getByRole("option", { name: "Asha Rao Kaveri Foods" }).waitFor();
  await shot("8-find");
  await page.keyboard.press("Enter");
  await page.getByRole("heading", { name: "Asha Rao", exact: true }).waitFor();
  await page.locator("#top").getByRole("button", { name: "Add" }).click();
  await page.locator(".menu").getByRole("button", { name: "Add contact" }).click();
  await dialog.getByRole("button", { name: "Cancel" }).click();
  // The assistant opens beside the page, is as wide as you like, and never squeezes the page away.
  await page.keyboard.press("Control+j");
  const dock = page.locator("#dock"), wide = () => dock.evaluate(d => d.offsetWidth);
  await see("I wrote an invitation for Asha Rao.", dock);
  await shot("8-panel");
  await dock.getByRole("button", { name: "Go agentic" }).click();
  assert.equal(await page.locator("#main").isVisible(), false);
  await see("I wrote an invitation for Asha Rao.", dock);
  await page.keyboard.press("Escape");
  assert.equal(await page.locator("#main").isVisible(), true);
  await see("Go agentic", dock);
  const grip = page.getByRole("separator"), before = await wide(), at = await grip.boundingBox();
  await page.mouse.move(at.x + 5, 300);
  await page.mouse.down();
  await page.mouse.move(at.x - 95, 300);
  await page.mouse.up();
  assert.equal(await wide(), before + 100);
  await grip.press("ArrowRight");
  assert.equal(await wide(), before + 76);
  await page.mouse.move(at.x - 71, 300);
  await page.mouse.down();
  await page.mouse.move(0, 300);
  await page.mouse.up();
  assert.equal(await wide(), 1280 - 560);
  await shot("8-panel-wide");
  await page.keyboard.press("Escape");
  await dock.waitFor({ state: "hidden" });
  await page.getByRole("button", { name: "Show the names in the menu" }).click();
  await shot("8-menu-narrow");
  await page.reload();
  await page.getByRole("heading", { name: "Contacts" }).waitFor();
  assert.ok(await page.locator("#app.slim").count(), "the menu stays narrow");

  // What a person can press on each page, by name. A phone may show it elsewhere, never leave it out.
  const actions = () => page.evaluate(() => [...document.querySelectorAll("#main :is(button, select, input, textarea)")].filter(x => x.checkVisibility()).map(x => x.getAttribute("aria-label") ?? x.labels?.[0]?.innerText ?? x.innerText).map(x => x.trim()).filter(Boolean));
  const places = ["Today", "Calendar", "Contacts", "Companies", "Deals", "Approvals", "Assistant", "Apps", "Settings"], bar = page.locator("#bar");
  const pages = [...places.map(p => [p, async () => {}]), ["Contacts", () => click("Asha Rao", false)], ["Companies", () => click("Kaveri Foods", false)], ["Deals", () => click("Monthly retainer")], ["Deals", () => click("List")], ["Deals", () => click("Forecast")], ["Deals", () => click("Board")]];
  const onComputer = [];
  for (const [place, then] of pages) { await nav(place); await then(); await page.waitForTimeout(150); onComputer.push(await actions()); }
  await page.setViewportSize({ width: 800, height: 700 });
  for (const place of places) { await nav(place); await page.waitForTimeout(100); await shot(`9-narrow-${place.toLowerCase()}`); }
  await page.setViewportSize({ width: 360, height: 740 });
  for (const [i, [place, then]] of pages.entries()) {
    const direct = bar.getByRole("button", { name: place });
    if (await direct.count()) await direct.click();
    else { await bar.getByRole("button", { name: "More" }).click(); await dialog.getByRole("button", { name: place }).click(); }
    await then();
    await page.waitForTimeout(150);
    const here = new Set(await actions());
    if (place === "Approvals") { await page.locator(".queued").first().click(); for (const a of await actions()) here.add(a); }
    // Orders are under Sort, the apps under More, what a deal's row leaves out is changed on its page,
    // and a week is one day with the other six above it.
    const elsewhere = { Contacts: /^Changed$/, Calendar: /^Week$/, Assistant: /^See the apps$/, Deals: /^(Amount|Should close on)$|^Edit .+ of / }[place];
    assert.deepEqual(onComputer[i].filter(a => !here.has(a) && !elsewhere?.test(a)), [], `${place} is missing something on a phone`);
    await shot(`9-phone-${place.toLowerCase()}${i < places.length ? "" : `-${i}`}`);
  }
  await bar.getByRole("button", { name: "Contacts" }).click();
  await click("Import");
  await page.locator("#main input[type=file]").setInputFiles(list);
  await see("What will happen");
  await shot("9-phone-import");
  await bar.getByRole("button", { name: "More" }).click();
  await shot("9-phone-more");
  await dialog.getByRole("button", { name: "Change the bottom bar" }).click();
  await dialog.getByLabel("Place 2").selectOption({ label: "Assistant" });
  await dialog.getByRole("button", { name: "Close" }).click();
  await bar.getByRole("button", { name: "Assistant" }).click();
  await page.locator("#main .composer").waitFor();
  await bar.getByRole("button", { name: "Deals" }).click();
  await page.locator("#top").getByRole("button", { name: "Assistant" }).click();
  await shot("9-phone-panel");
  await page.locator("#dock").getByRole("button", { name: "Close the panel" }).click();
  await page.addInitScript(() => { window.locked = true; });
  await page.reload();
  await see("Unlock your keychain");

  assert.ok(!(await text()).includes("undefined"));
  assert.deepEqual(problems, []);
  await browser.close();
  server.close();
  console.log("ui smoke passed");
})().catch(async e => { console.error(e); if (SHOTS) await require.main.page?.screenshot({ path: path.join(SHOTS, "failed.png") }); process.exit(1); });
