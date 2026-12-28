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
  const store = JSON.parse(sessionStorage.getItem("db") || "null") ?? { business: null, contacts: [], companies: [], deals: [], tasks: [], drafts: [], notes: [], activities: [], history: [] };
  const stage = (name, outcome) => ({ id: name.toLowerCase().replaceAll(" ", "_"), pipeline: "main", name, outcome });
  const templates = [{ id: "general", name: "Any business", deal: "Deal", stages: ["New", "Talking", "Quote sent", "Deciding"], won: "Won", lost: "Lost", fields: [] },
    { id: "agency", name: "Agency or freelancer", deal: "Project", stages: ["Enquiry", "Discovery call", "Proposal sent", "Negotiation"], won: "Signed", lost: "Lost", fields: ["Service"] }];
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
  const named = x => ({ ...x, contact: store.contacts.find(c => c.id === x.contact_id)?.name ?? null, deal: store.deals.find(d => d.id === x.deal_id)?.title ?? null });
  const value = deals => { const sum = {}; for (const d of deals) if (d.amount != null) sum[d.currency] = (sum[d.currency] ?? 0) + d.amount; return sum; };
  const listeners = {}, calls = window.calls = [];
  const commands = {
    doctor: () => ({ runtime: "linux", environment: false, workspace: null, configured: false, cli: "swy 2.28.5", token: false, locked: window.locked ?? false, session: null }),
    app_settings: () => ({ agent: store.agent ?? "none", mode: "agentic", stored: true }),
    save_app_settings: a => { store.agent = a.agent; },
    crm_home: () => {
      const outcome = d => store.business.stages.find(s => s.id === d.stage).outcome, stages = {};
      for (const d of store.deals) { const x = stages[d.stage] ??= [0, {}]; x[0]++; if (d.amount != null) x[1][d.currency] = (x[1][d.currency] ?? 0) + d.amount; }
      const open = store.deals.filter(d => outcome(d) === "open");
      return structuredClone({ business: store.business, templates, currencies: ["INR", "USD", "GBP"], tasks: store.tasks.filter(x => !x.done).map(named), waiting: store.drafts.filter(needs).map(named),
        summary: { contacts: store.contacts.length, open_deals: open.length, open_value: value(open), won_deals: 0, won_value: {}, open_tasks: 0, waiting_drafts: 0, stages } });
    },
    crm_contacts: ({ query }) => {
      const rows = store.contacts.map(c => ({ ...c, company: company(c)?.name ?? "", next_task: "", next_due: "", open_deals: 0 }));
      if (window.broken) throw "The disk is full.";
      rows.sort((a, b) => a.name.localeCompare(b.name) * (query.descending ? -1 : 1));
      return { rows: rows.filter(c => JSON.stringify(c).toLowerCase().includes((query.search ?? "").toLowerCase())), next: null };
    },
    crm_deals: ({ query }) => ({ rows: store.deals.map(named).filter(d => JSON.stringify(d).toLowerCase().includes((query.search ?? "").toLowerCase())), next: null }),
    contact_card: a => {
      const contact = store.contacts.find(c => c.id === a.id), of = list => store[list].filter(x => x.contact_id === a.id);
      if (!contact) throw "That contact is gone.";
      return structuredClone({ contact, company: company(contact), deals: of("deals"), tasks: of("tasks"), notes: of("notes"), drafts: of("drafts") });
    },
    crm_board: a => store.business.stages.filter(s => s.pipeline === a.pipeline).map(s => { const here = store.deals.filter(d => d.stage === s.id); return structuredClone({ stage: s.id, count: here.length, value: value(here), deals: here.map(named) }); }),
    past_drafts: () => store.drafts.filter(d => !needs(d)).map(named),
    set_business: a => {
      if (!a.name.trim()) throw "Enter the name of your business.";
      const x = templates.find(k => k.id === a.template);
      store.business = { name: a.name, template: a.template, currency: a.currency, pipelines: [{ id: "main", name: "Sales" }], fields: x.fields.map(name => ({ id: `f-${name}`, on: "deal", kind: "text", name, options: [], removed: false })), stages: [...x.stages.map(s => stage(s, "open")), stage(x.won, "won"), stage(x.lost, "lost")] };
    },
    save_contact: a => {
      if (!a.input.name.trim()) throw "Enter a name.";
      const { company, ...rest } = a.input;
      let c = company && store.companies.find(x => x.name === company);
      if (company && !c) store.companies.push(c = { id: id(), name: company, created: now() });
      did(`Added ${rest.name}`);
      return put("contacts", a.id, { ...rest, company_id: c?.id ?? null }, { more_emails: [], more_phones: [], legal: "", consent: {} });
    },
    add_activity: a => put("activities", null, { ...a.input, at: new Date(a.input.at).toISOString() }),
    contact_timeline: a => {
      const of = (list, make) => store[list].filter(x => x.contact_id === a.id).map(make);
      return { next: null, rows: [...of("activities", x => ({ ...x, detail: x.text })), ...of("notes", x => ({ at: x.created, kind: "note", id: x.id, title: "", detail: x.text })), ...of("tasks", x => ({ at: x.created, kind: "task", id: x.id, title: x.title, detail: x.due })),
        ...of("drafts", x => ({ at: x.updated, kind: "draft", id: x.id, title: x.action.subject ?? x.action.title, detail: x.state }))].sort((x, y) => y.at.localeCompare(x.at)) };
    },
    back_up: a => { if (a.passphrase.length < 12) throw "Use a passphrase of at least 12 characters."; return "/home/demo/Downloads/SwytchFlow backup.swytchflow"; },
    restore_backup: a => { window.restored = new TextDecoder().decode(a); },
    save_stages: a => { store.business.stages = a.stages.map(s => ({ ...s, id: s.id ?? id(), pipeline: a.pipeline })); for (const d of store.deals) d.stage = a.moves[d.stage] ?? d.stage; },
    save_pipeline: a => { const p = { id: id(), name: a.name }; store.business.stages.push(...store.business.stages.map(s => ({ ...s, id: id(), pipeline: p.id }))); store.business.pipelines.push(p); },
    save_field: a => { const f = store.business.fields.find(x => x.id === a.id); if (f) return Object.assign(f, a.input); store.business.fields.push({ id: id(), on: a.on, kind: a.kind, removed: false, options: [], ...a.input }); },
    save_company: a => put("companies", a.id, a.input),
    save_deal: a => {
      const input = { ...a.input };
      if ("amount" in input) input.amount = input.amount ? Math.round(Number(input.amount) * 100) : null;
      did(a.id ? "Changed a deal" : `Added ${input.title}`);
      return put("deals", a.id, input, { stage_since: new Date(Date.now() - 3 * 864e5).toISOString() });
    },
    add_task: a => { did(`Added task ${a.input.title}`); return put("tasks", null, { contact_id: null, deal_id: null, ...a.input }, { done: false }); },
    finish_task: a => put("tasks", a.id, { done: a.done }),
    add_note: a => put("notes", null, { contact_id: a.contactId, text: a.text }),
    delete_contact: a => { store.contacts = store.contacts.filter(c => c.id !== a.id); },
    crm_history: a => store.history.slice(0, a.limit),
    undo_change: a => { store.history.find(x => x.seq === a.seq).undone = true; return "Undone."; },
    draft_email: a => put("drafts", null, { contact_id: a.contactId, deal_id: null, by: "person", state: "waiting", note: "", hash: "h1", action: { kind: "email", to: store.contacts.find(c => c.id === a.contactId).email, subject: a.subject, body: a.body, marketing: a.marketing } }),
    edit_draft: a => put("drafts", a.id, { action: a.action, hash: "h2" }),
    renew_draft: a => put("drafts", a.id, { state: "waiting" }),
    reject_draft: a => put("drafts", a.id, { state: "rejected" }),
    settle_draft: a => put("drafts", a.id, { state: a.wentOut ? "sent" : "waiting" }),
    approve_draft: a => { if (store.drafts.find(d => d.id === a.id).hash !== a.seen) throw "This draft changed after you opened it. Read it again."; throw "Gmail is not connected yet."; },
    settings_info: () => ({ data_dir: "/home/demo/.local/share/swytchflow", version: "0.1.0" }),
    swytchcode_usage: () => ({ month: "2026-12", used: 0, limit: null, here: 0, plan: null, reached: false }),
    updates_offered: () => false, readiness: () => ({ agent: store.agent === "hermes" ? "running" : "off" }),
    hermes_status: () => ({ installed: true, running: true, gemini: false, signed_in: "hermes", sandbox: { state: "sandboxed" } }),
    agent_key_status: () => true, assistant_cli: () => [true, ""], agent_port_open: () => true,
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
    const file = path.join(UI, req.url === "/" ? "index.html" : decodeURIComponent(req.url.split("?")[0]));
    if (!file.startsWith(UI) || !fs.existsSync(file)) { res.writeHead(404); return res.end(); }
    res.writeHead(200, { "Content-Type": TYPES[path.extname(file)] ?? "application/octet-stream", "Content-Security-Policy": CSP });
    fs.createReadStream(file).pipe(res);
  }).listen(0, "127.0.0.1");
  await new Promise(r => server.once("listening", r));
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: SHOTS ? 2 : 1 });
  page.setDefaultTimeout(5000);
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

  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  await see("Tell us about your business");
  await click("Open SwytchFlow");
  await see("Enter the name of your business.");
  await page.getByLabel("Business name").fill("Northlight Studio");
  await page.getByLabel("Type of business").selectOption("agency");
  await shot("1-business");
  await click("Open SwytchFlow");
  await see("Add your first contact");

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
    await dialog.getByLabel("Amount").fill(amount);
    await dialog.getByLabel("Step").selectOption(stage);
    await dialog.getByRole("button", { name: "Add", exact: true }).click();
    await page.getByRole("button", { name: title }).waitFor();
  }
  await see("₹3,70,000.50 open");
  await shot("2-deals");
  await page.getByLabel("Step of Product photos").selectOption("discovery_call");
  await page.locator(".col", { hasText: "Discovery call" }).getByRole("button", { name: "Product photos" }).waitFor();
  assert.deepEqual((await last("save_deal")).input, { stage: "discovery_call" });
  // Both ends of the drag in view first: a scroll while the button is down would pick up the card next to it.
  await page.locator(".col.won").evaluate(c => { c.parentElement.scrollLeft = c.offsetLeft + c.offsetWidth - c.parentElement.offsetLeft - c.parentElement.clientWidth; });
  await page.locator(".dealcard", { hasText: "Product photos" }).dragTo(page.locator(".col.won"));
  await page.locator(".col.won").getByRole("button", { name: "Product photos" }).waitFor();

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
  await see("Nothing is planned", page.locator("#dock"));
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
  await see("asha@example.com, asha@home.example, a.rao@example.com");
  assert.deepEqual((await last("save_contact")).input.consent, { state: "given", source: "Form on the website", day: "" });
  await page.locator("section", { has: page.getByRole("heading", { name: "Company" }) }).last().getByRole("button", { name: "Edit" }).click();
  await dialog.getByLabel("Website").fill("kaveri.example");
  await dialog.getByRole("button", { name: "Save" }).click();
  await see("kaveri.example");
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

  await nav("Settings");
  await click("Assistant");
  await page.locator("#main").getByRole("button", { name: "Assistant" }).click();
  await page.getByLabel("Assistant", { exact: true }).locator("select").or(page.locator("select[aria-label=Assistant]")).first().selectOption("hermes");
  await see("Runs without access to your files or keys");
  await shot("4-settings");
  await nav("Assistant");
  await see("What should I do?");
  await page.getByLabel("Message the assistant").fill("Invite Asha to a kick-off call tomorrow at 3");
  await click("Send");
  await see("I wrote an invitation for Asha Rao.");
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
  await page.getByLabel("Pipeline", { exact: true }).selectOption({ label: "Renewals" });
  await page.waitForFunction(() => !document.querySelector(".dealcard"));
  await nav("Apps");
  await see("Swytchcode passes it on");
  await see("Razorpay");
  await shot("8-apps");
  await nav("Settings");
  await page.locator(".setnav").getByRole("button", { name: "Swytchcode" }).click();
  await click("Sign in with browser");
  await see("Sign in to Swytchcode");
  await click("Cancel");
  await page.keyboard.press("Alt+4");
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
  const places = ["Today", "Contacts", "Deals", "Approvals", "Assistant", "Apps", "Settings"], bar = page.locator("#bar");
  const pages = [...places.map(p => [p, async () => {}]), ["Contacts", () => click("Asha Rao", false)]];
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
    const elsewhere = { Contacts: ["Changed"], Assistant: ["See the apps"] }[place] ?? [];  // under Sort, and under More
    assert.deepEqual(onComputer[i].filter(a => !here.has(a) && !elsewhere.includes(a)), [], `${place} is missing something on a phone`);
    await shot(`9-phone-${place.toLowerCase()}${i < places.length ? "" : "-one"}`);
  }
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
})().catch(e => { console.error(e); process.exit(1); });
