// Shared behaviour of both mockups: state, words, forms, overlays and the pieces that screens are made of.
const S = { db: seed(), r: "today", f: {}, ob: null };
const D = () => S.db;
const X = {};            // each variant fills this: shell, page, list, record
const A = {};            // every button's behaviour, by name
const $ = (q, e = document) => e.querySelector(q);
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const by = (k, id) => D()[k].find(x => x.id == id);
const P = id => by("contacts", id), CO = id => by("companies", id);
const who = id => (D().team.find(t => t.id == id) || { n: "Nobody" }).n;
const RATE = { INR: 1, USD: 85, GBP: 108 };
const cash = (a, c = D().cur) => new Intl.NumberFormat(c == "INR" ? "en-IN" : c == "GBP" ? "en-GB" : "en-US", { style: "currency", currency: c, maximumFractionDigits: 0 }).format(a);
const base = d => d.a * RATE[d.cur || "INR"] / RATE[D().cur];
const sum = (l, f = base) => l.reduce((t, x) => t + f(x), 0);
const dt = n => { const x = new Date(); x.setHours(12, 0, 0, 0); x.setDate(x.getDate() + n); return x; };
const day = (n, o = { day: "numeric", month: "short" }) => dt(n).toLocaleDateString("en-GB", o);
const when = n => n === 0 ? "Today" : n === 1 ? "Tomorrow" : n === -1 ? "Yesterday" : n < 0 && n > -7 ? `${-n} days ago` : n > 0 && n < 7 ? day(n, { weekday: "long" }) : day(n);
const wl = n => { const s = when(n); return /^(To|Yes)/.test(s) ? lo(s) : s; };
const hr = h => `${String(Math.floor(h)).padStart(2, 0)}:${h % 1 ? "30" : "00"}`;
const pl = (n, s, p = s + "s") => `${n} ${n == 1 ? s : p}`;
const wait = () => D().approvals.filter(a => a.st == "waiting");
const live = () => D().deals.filter(d => d.st < D().stages.length - 2);

// Places in the app. hue colours the icon in variant B.
const MOD = {
  today: ["Today", "home", "#c9680c"], inbox: ["Inbox", "inbox", "#2468b4"], calendar: ["Calendar", "calendar", "#b23a48"], tasks: ["Tasks", "task", "#6a4fb0"],
  contacts: ["Contacts", "contacts", "#0e7c7b", "Contact"], companies: ["Companies", "company", "#4a5d8f", "Company"], deals: ["Deals", "deals", "#c9680c", "Deal"], tickets: ["Support", "support", "#b23a48", "Ticket"],
  invoices: ["Quotes and invoices", "invoice", "#2b7a3f", "Invoice"], products: ["Products", "parcel", "#94621b", "Product"], reports: ["Reports", "report", "#2468b4"],
  campaigns: ["Campaigns", "campaign", "#a83a7a", "Campaign"], automations: ["Automations", "automation", "#6a4fb0", "Automation"], files: ["Files", "folder", "#94621b", "File"],
  approvals: ["Approvals", "approvals", "#c9680c"], assistant: ["Assistant", "assistant", "#2468b4"], apps: ["Apps", "apps", "#0e7c7b", "App"], prefs: ["Settings", "settings", "#5b5f66"],
};
const FIXED = ["today", "approvals", "assistant", "apps", "prefs"];
const w = k => D().words[k]?.[0] || MOD[k][0], w1 = k => D().words[k]?.[1] || MOD[k][3] || MOD[k][0];
const lo = s => s.toLowerCase();
const on = k => !D().off.includes(k);

// Pieces
const HUES = ["#8a4b12", "#1f5d8c", "#0f6b62", "#7a3560", "#4c4f9b", "#5f6a1e", "#94402f", "#46606e"];
const av = (n, z = "") => { let h = 0; for (const c of n) h = h * 31 + c.charCodeAt(0) >>> 0; return `<span class="av ${z}" style="--h:${HUES[h % 8]}" aria-hidden="true">${esc(n == "You" ? "Y" : n.split(" ").map(x => x[0]).join("").slice(0, 2))}</span>`; };
const bt = (t, a, v = "", i = "", c = "") => `<button class="bt ${c}" data-a="${a}" data-v="${esc(v)}">${i ? ic(i, 18) : ""}<span>${t}</span></button>`;
const ib = (t, a, v = "", i, c = "") => `<button class="ib ${c}" data-a="${a}" data-v="${esc(v)}" aria-label="${esc(t)}" data-tip="${esc(t)}">${ic(i)}</button>`;
const lk = (t, a, v = "", c = "") => `<button class="lk ${c}" data-a="${a}" data-v="${esc(v)}">${t}</button>`;
const tg = (t, a, v, yes) => `<button class="tg" role="switch" aria-checked="${!!yes}" aria-label="${esc(t)}" data-a="${a}" data-v="${esc(v)}"><i></i></button>`;
const seg = (l, a, cur) => `<div class="seg">${l.map(([v, t, i]) => `<button data-a="${a}" data-v="${v}" aria-pressed="${v == cur}">${i ? ic(i, 17) : ""}${t}</button>`).join("")}</div>`;
const tabs = (l, a, cur) => `<div class="tabs" role="tablist">${l.map(([v, t, n]) => `<button role="tab" aria-selected="${v == cur}" data-a="${a}" data-v="${v}">${t}${n ? `<small>${n}</small>` : ""}</button>`).join("")}</div>`;
const TONE = { Won: "g", Paid: "g", Accepted: "g", Solved: "g", Live: "g", Done: "g", Customer: "g", Connected: "g", Sent: "b", "Failed, tried again": "r", Lead: "b", Open: "b", Scheduled: "b", Meeting: "b", Overdue: "r", High: "r", Lost: "n", Due: "y", Proposal: "y", "Waiting on customer": "y" };
const st = t => `<span class="st ${TONE[t] || "n"}">${esc(t)}</span>`;
const tagz = l => (l || []).map(t => `<span class="tag">${esc(t)}</span>`).join("");
const per = (id, z = "s") => { const p = P(id); return p ? `<button class="per" data-a="go" data-v="contacts-${p.id}">${av(p.n, z)}<span>${esc(p.n)}</span></button>` : ""; };
const own = id => `<span class="own" data-tip="${esc(who(id))}">${av(who(id), "s")}<span>${esc(who(id))}</span></span>`;
const warm = n => `<span class="warm" data-tip="Warmth ${n} of 5, from replies in the last 30 days" aria-label="Warmth ${n} of 5">${[1, 2, 3, 4, 5].map(i => `<i class="${i <= n ? "on" : ""}"></i>`).join("")}</span>`;
const empty = (i, t, x, b = "") => `<div class="empty">${ic(i, 44)}<h3>${t}</h3><p>${x}</p>${b}</div>`;
const kv = l => `<dl class="kv">${l.filter(x => x[1]).map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl>`;
const bars = (l, f = x => x, go) => { const m = Math.max(1, ...l.map(x => x[1])); return `<div class="bars">${l.map(x => `<${go ? `button data-a="go" data-v="${go}"` : "div"} class="bar" data-tip="${esc(x[0])}: ${esc(f(x[1]))}${x[2] ? `, ${x[2]}` : ""}"><span>${esc(x[0])}</span><i><b style="width:${x[1] / m * 100}%"></b></i><em>${f(x[1])}</em></${go ? "button" : "div"}>`).join("")}</div>`; };
const cols = (l, f) => { const m = Math.max(...l.map(x => x[1])); return `<div class="cols">${l.map((x, i) => `<div data-tip="${x[0]}: ${f(x[1])}"><em>${i == l.length - 1 || x[1] == m ? f(x[1]) : ""}</em><i style="height:calc((100% - 26px) * ${(x[1] / m).toFixed(3)})"></i><span>${x[0]}</span></div>`).join("")}</div>`; };
const sec = (t, body, more = "", c = "") => `<section class="sec ${c}"><header><h2>${t}</h2>${more}</header>${body}</section>`;
const lines = l => `<div class="lines">${l.join("")}</div>`;

// What changed, with undo
let tt, waiting;
const toast = (t, undo) => { $("#toast").innerHTML = `<div class="toast" role="status">${ic("check", 18)}<span>${t}</span>${undo ? lk("Undo", "undo") : ""}${ib("Close", "untoast", "", "close")}</div>`; clearTimeout(tt); tt = setTimeout(A.untoast, 5200); };
A.untoast = () => { $("#toast").innerHTML = ""; };
let back = null;
const act = (t, fn) => { back = JSON.stringify(D()); fn(); D().log.unshift(["You", lo(t[0]) + t.slice(1), "Just now"]); render(); toast(esc(t), 1); };
A.undo = () => { if (!back) return; S.db = JSON.parse(back); back = null; clearTimeout(waiting); render(); toast("Undone"); };

// Moving around
const go = r => { S.r = r; S.nav = 1; shut(); if (("#" + r) != location.hash) history.pushState(null, "", "#" + r); const [k, id] = split(r); if (id && REC[k]) { S.tabs = [r, ...(S.tabs || []).filter(x => x != r)].slice(0, 5); } render(); scrollTo(0, 0); };
const split = r => { const i = r.indexOf("-"); return i < 0 ? [r] : [r.slice(0, i), r.slice(i + 1)]; };
A.go = v => go(v);
A.closetab = v => { S.tabs = S.tabs.filter(x => x != v); if (S.r == v) go(split(v)[0]); else render(); };
A.f = (v, el) => { const i = v.indexOf(":"); S.f[v.slice(0, i)] = v.slice(i + 1); render(); };   // any filter, tab or view choice: "name:value"
const F = (k, d) => S.f[k] ?? d;

function render() {
  const keep = [...document.querySelectorAll("[data-k]")].map(e => [e.dataset.k, e.scrollTop, e.scrollLeft]);
  const el = document.activeElement, id = el?.id, sel = id && "selectionStart" in el ? el.selectionStart : null, fa = !id && el?.dataset?.a && [el.dataset.a, el.dataset.v];
  const [k, x] = split(S.r);
  document.documentElement.dataset.size = D().look.size;
  if (D().look.theme) document.documentElement.dataset.theme = D().look.theme;
  $("#app").innerHTML = S.ob != null ? onboard() : X.shell(k, x);
  document.body.classList.toggle("nav", !!S.nav);
  if (!S.nav) for (const [n, t, l] of keep) { const e = $(`[data-k="${n}"]`); if (e) { e.scrollTop = t; e.scrollLeft = l; } }
  document.querySelectorAll("[data-end]").forEach(e => e.scrollTop = 1e6);
  S.nav = 0;
  if (id && $("#" + id)) { const e = $("#" + id); e.focus({ preventScroll: true }); if (sel != null) try { e.setSelectionRange(sel, sel); } catch { } }
  else if (fa) [...document.querySelectorAll(`[data-a="${fa[0]}"]`)].find(e => e.dataset.v == fa[1])?.focus({ preventScroll: true });
}

// Overlays: one dialog, one menu
let from;
const dialog = (t, body, foot = "", c = "") => { shutMenu(); if (!$("#ov").innerHTML) from = document.activeElement; $("#ov").innerHTML = `<div class="veil" data-a="shut"></div><div class="dlg ${c}" role="dialog" aria-modal="true" aria-label="${esc(t)}"><header><h2>${t}</h2>${ib("Close", "shut", "", "close")}</header><div class="dbody">${body}</div>${foot ? `<footer>${foot}</footer>` : ""}</div>`; const e = $("#ov input,#ov textarea,#ov select") || $("#ov footer .pri") || $("#ov .ib"); e?.focus(); };
const shut = () => { $("#ov").innerHTML = ""; shutMenu(); if (from?.isConnected) from.focus(); from = null; };
const shutMenu = () => { $("#mn").innerHTML = ""; };
A.shut = shut;
const menu = (el, l, title = "") => {
  const r = el.getBoundingClientRect();
  $("#mn").innerHTML = `<div class="menu" role="menu">${title ? `<b>${title}</b>` : ""}${l.map(x => x ? `<button role="menuitem" data-a="${x[2]}" data-v="${esc(x[3] ?? "")}" class="${x[4] || ""}">${ic(x[1], 18)}<span>${x[0]}</span></button>` : "<hr>").join("")}</div>`;
  const m = $(".menu"), h = m.offsetHeight, wd = m.offsetWidth;
  m.style.left = Math.max(8, Math.min(r.left, innerWidth - wd - 8)) + "px";
  m.style.top = (r.bottom + h + 8 > innerHeight ? Math.max(8, r.top - h - 6) : r.bottom + 6) + "px";
  $("button", m).focus();
};

// Forms
const opt = (l, v) => l.map(x => { const [a, b] = Array.isArray(x) ? x : [x, x]; return `<option value="${esc(a)}" ${a == v ? "selected" : ""}>${esc(b)}</option>`; }).join("");
const field = ([k, t, ty = "text", o, v]) => `<label class="fl ${ty == "area" || ty == "wide" ? "wide" : ""}"><span>${t}</span>${ty == "sel" ? `<select id="f-${k}">${opt(o, v)}</select>` : ty == "area" ? `<textarea id="f-${k}" rows="4" placeholder="${esc(o || "")}">${esc(v)}</textarea>` : `<input id="f-${k}" type="${ty == "wide" ? "text" : ty}" placeholder="${esc(o || "")}" value="${esc(v)}">`}</label>`;
const people = () => D().contacts.map(p => [p.id, p.n]), firms = () => [["", "None"], ...D().companies.map(c => [c.id, c.n])], mates = () => D().team.map(t => [t.id, t.n]);
const val = k => $("#f-" + k)?.value.trim() ?? "";
const iso = n => { const x = dt(n); return `${x.getFullYear()}-${String(x.getMonth() + 1).padStart(2, 0)}-${String(x.getDate()).padStart(2, 0)}`; };
const off = s => { if (!s) return 0; const [y, m, d] = s.split("-"); return Math.round((new Date(y, m - 1, d, 12) - dt(0)) / 864e5); };
const nid = k => Math.max(0, ...D()[k].map(x => x.id)) + 1;
const FORM = {
  contact: { t: () => `New ${lo(w1("contacts"))}`, i: "lead", f: x => [["n", "Full name", "text", "Asha Rao", x?.n], ["e", "Email", "email", "name@example.com", x?.e], ["p", "Phone", "tel", "+91", x?.p], ["co", "Company", "sel", firms(), x?.co], ["r", "Role", "text", "Owner", x?.r], ["st", "Type", "sel", ["Lead", "Customer", "Past customer"], x?.st], ["src", "Where they found you", "sel", ["Referral", "Website form", "WhatsApp", "Google search", "Instagram", "LinkedIn", "Trade show"], x?.src], ["o", "Looked after by", "sel", mates(), x?.o]], need: "n",
    save: (v, x) => { v.co = +v.co || 0; v.o = +v.o; if (x) return Object.assign(x, v), `Saved ${v.n}`; D().contacts.unshift({ id: nid("contacts"), last: 0, warm: 1, star: 0, tags: [], time: "IST", ...v }); S.r = "contacts-" + D().contacts[0].id; return `Added ${v.n}`; } },
  company: { t: () => `New ${lo(w1("companies"))}`, i: "company", f: x => [["n", "Name", "text", "Banyan Hotels", x?.n], ["k", "Line of work", "text", "Hospitality", x?.k], ["city", "City", "text", "Jaipur", x?.city], ["c", "Country", "sel", ["India", "United Kingdom", "United States"], x?.c], ["web", "Website", "text", "example.com", x?.web], ["o", "Looked after by", "sel", mates(), x?.o]], need: "n",
    save: (v, x) => { v.o = +v.o; if (x) return Object.assign(x, v), `Saved ${v.n}`; D().companies.unshift({ id: nid("companies"), size: "", tags: [], ...v }); S.r = "companies-" + D().companies[0].id; return `Added ${v.n}`; } },
  deal: { t: () => `New ${lo(w1("deals"))}`, i: "deals", f: x => [["n", "Name", "text", "Menu redesign", x?.n], ["p", w1("contacts"), "sel", people(), x?.p], ["a", "Amount", "number", "50000", x?.a], ["cur", "Currency", "sel", ["INR", "USD", "GBP"], x?.cur || D().cur], ["st", "Stage", "sel", D().stages.map((s, i) => [i, s[0]]), x?.st], ["close", "Expected by", "date", "", iso(x?.close ?? 14)], ["next", "Next step", "text", "First call", x?.next], ["o", "Looked after by", "sel", mates(), x?.o]], need: "n",
    save: (v, x) => { v = { ...v, a: +v.a || 0, p: +v.p, o: +v.o, st: +v.st, close: off(v.close) }; v.co = P(v.p)?.co || 0; if (x) return Object.assign(x, v), `Saved ${v.n}`; D().deals.unshift({ id: nid("deals"), age: 0, nd: 1, ...v }); return `Added ${v.n}`; } },
  task: { t: () => "New task", i: "task", f: x => [["n", "What needs doing?", "wide", "Call back about the quote", x?.n], ["p", "About", "sel", [["0", "Nobody"], ...people()], x?.p], ["d", "Due", "date", "", iso(x?.d ?? 0)], ["t", "Time", "time", "", x?.t], ["o", "Who does it", "sel", mates(), x?.o], ["list", "List", "sel", ["Sales", "Delivery", "Money", "Support"], x?.list], ["pr", "Priority", "sel", [["0", "Normal"], ["1", "High"]], x?.pr]], need: "n",
    save: (v, x) => { v = { ...v, p: +v.p, o: +v.o, pr: +v.pr, d: off(v.d) }; if (x) return Object.assign(x, v), `Saved ${v.n}`; D().tasks.unshift({ id: nid("tasks"), k: "task", done: 0, ...v }); return `Added ${v.n}`; } },
  event: { t: () => "New meeting", i: "calendar", f: x => [["n", "Title", "wide", "Kick-off call", x?.n], ["p", "With", "sel", [["0", "Just the team"], ...people()], x?.p], ["d", "Day", "date", "", iso(x?.d ?? 1)], ["s", "Starts", "sel", Array.from({ length: 24 }, (_, i) => [8 + i / 2, hr(8 + i / 2)]), x?.s ?? 11], ["h", "Length", "sel", [[.5, "30 minutes"], [1, "1 hour"], [1.5, "1.5 hours"], [2, "2 hours"]], x?.h ?? .5], ["k", "How", "sel", [["video", "Video call"], ["call", "Phone"], ["pin", "At their place"], ["meeting", "At our place"]], x?.k]], need: "n",
    save: (v, x) => { v = { ...v, p: +v.p, d: off(v.d), s: +v.s, h: +v.h }; if (x) return Object.assign(x, v), `Moved ${v.n}`; D().events.push({ id: nid("events"), ...v }); return `Booked ${v.n}`; } },
  invoice: { t: () => "New quote or invoice", i: "invoice", f: x => [["k", "What is it", "sel", ["Quote", "Invoice"], x?.k], ["p", "For", "sel", people(), x?.p], ["item", "First line", "sel", D().products.map(p => [p.id, `${p.n}, ${cash(p.a, "INR")}`])], ["q", "Quantity", "number", "1", 1], ["d", "Pay or reply by", "date", "", iso(14)]], need: "",
    save: v => { const p = by("products", v.item), q = Math.max(1, +v.q || 1), x = { id: nid("invoices"), no: (v.k == "Quote" ? "Q-" : "INV-") + (v.k == "Quote" ? 120 : 207) + "", k: v.k, p: +v.p, co: P(v.p).co, a: p.a * q, cur: "INR", st: "Draft", d: off(v.d), items: [[p.n, q, p.a]] }; while (D().invoices.some(i => i.no == x.no)) x.no = x.no.replace(/\d+$/, n => +n + 1); D().invoices.unshift(x); S.r = "invoices-" + x.id; return `Created ${x.no}`; } },
  product: { t: () => "New product or service", i: "parcel", f: x => [["n", "Name", "text", "Roll-up banner", x?.n], ["k", "Kind", "sel", ["Product", "Service", "Subscription"], x?.k], ["a", "Price in rupees", "number", "6500", x?.a], ["unit", "Charged", "sel", ["each", "per hour", "per day", "per month"], x?.unit], ["sku", "Code", "text", "PRT-06", x?.sku], ["stock", "In stock", "number", "Leave empty for services", x?.stock ?? ""]], need: "n",
    save: (v, x) => { v.a = +v.a || 0; v.stock = v.stock === "" ? null : +v.stock; if (x) return Object.assign(x, v), `Saved ${v.n}`; D().products.unshift({ id: nid("products"), sold: 0, ...v }); return `Added ${v.n}`; } },
  ticket: { t: () => "New ticket", i: "support", f: () => [["n", "What went wrong?", "wide", "Banner arrived damaged"], ["p", "Who asked", "sel", people()], ["pr", "Priority", "sel", ["Normal", "High", "Low"]], ["ch", "Came in by", "sel", ["Email", "WhatsApp", "Text message", "Call"]], ["o", "Who handles it", "sel", mates(), 4]], need: "n",
    save: v => { D().tickets.unshift({ id: nid("tickets"), no: Math.max(...D().tickets.map(t => t.no)) + 1, st: "Open", due: "1 day", ...v, p: +v.p, o: +v.o }); return `Opened ${v.n}`; } },
  campaign: { t: () => "New campaign", i: "campaign", f: () => [["n", "Name", "text", "Spring offer"], ["k", "Channel", "sel", ["Email", "WhatsApp", "Text message", "Form"]], ["aud", "Who gets it", "sel", ["Customers", "Leads", "Past customers", "Leads in India"]], ["d", "Send on", "date", "", iso(7)], ["x", "Message", "area", "Write it yourself, or ask the assistant for a first draft."]], need: "n",
    save: v => { D().campaigns.unshift({ id: nid("campaigns"), st: "Draft", size: { Customers: 214, Leads: 160, "Past customers": 38 }[v.aud] || 96, sent: 0, open: 0, click: 0, won: 0, n: v.n, k: v.k, aud: v.aud, d: off(v.d) }); return `Saved ${v.n} as a draft`; } },
  member: { t: () => "Invite a teammate", i: "lead", f: () => [["n", "Name", "text", "Priya Nair"], ["e", "Email", "email", "name@example.com"], ["r", "What they do", "sel", ["Sales", "Support", "Manager", "Accounts", "View only"]]], need: "n", save: v => { D().team.push({ id: nid("team"), on: 0, ...v }); return `Invited ${v.n}`; } },
  field: { t: () => "New field", i: "field", f: () => [["n", "Field name", "text", "Birthday"], ["on", "Shown on", "sel", ["contacts", "companies", "deals"].map(k => [k, w(k)])], ["ty", "Kind", "sel", ["Text", "Number", "Date", "Choice", "Yes or no", "File"]]], need: "n", save: v => { D().fields.push([v.on, v.n, v.ty]); return `Added the field ${v.n}`; } },
  stage: { t: () => "New stage", i: "deals", f: () => [["n", "Stage name", "text", "Negotiation"], ["pc", "Chance of winning, %", "number", "80", 80]], need: "n", save: v => { const at = D().stages.length - 2; D().deals.forEach(d => { if (d.st >= at) d.st++; }); D().stages.splice(at, 0, [v.n, Math.min(99, Math.max(0, +v.pc || 0))]); return `Added the stage ${v.n}`; } },
};
const KEY = { contact: "contacts", company: "companies", deal: "deals", task: "tasks", event: "events", product: "products" };
A.new = v => { const [k, id] = v.split(":"), f = FORM[k], x = id && KEY[k] ? by(KEY[k], id) : id === undefined ? null : { p: +id }; S.form = [k, id && KEY[k] ? id : null]; dialog(id && KEY[k] ? `Edit ${esc(x.n)}` : f.t(), `<form class="grid" data-form>${f.f(x).map(field).join("")}<button hidden></button></form><p class="bad" id="bad" role="alert"></p>`, bt("Cancel", "shut") + bt("Save", "save", "", "check", "pri")); };
A.newfor = v => { const [k, p, d] = v.split(":"); S.form = [k, null]; dialog(FORM[k].t(), `<form class="grid" data-form>${FORM[k].f({ p: +p, st: d ? +d : undefined }).map(field).join("")}<button hidden></button></form><p class="bad" id="bad" role="alert"></p>`, bt("Cancel", "shut") + bt("Save", "save", "", "check", "pri")); };
A.newat = v => { const [d, s] = v.split(":"); S.form = ["event", null]; dialog("New meeting", `<form class="grid" data-form>${FORM.event.f({ d: +d, s: +s }).map(field).join("")}<button hidden></button></form><p class="bad" id="bad" role="alert"></p>`, bt("Cancel", "shut") + bt("Save", "save", "", "check", "pri")); };
A.save = () => { const [k, id] = S.form, f = FORM[k], v = {}; for (const [n] of f.f(null)) v[n] = val(n); if (f.need && !v[f.need]) { $("#bad").textContent = "Please fill in the first field."; $("#f-" + f.need).focus(); return; } back = JSON.stringify(D()); const r0 = S.r, t = f.save(v, id ? by(KEY[k], id) : null); shut(); D().log.unshift(["You", lo(t[0]) + t.slice(1), "Just now"]); if (S.r != r0) { const r = S.r; S.r = r0; go(r); } else render(); toast(esc(t), 1); };
A.create = (v, el) => menu(el, [["contact", "contacts"], ["company", "companies"], ["deal", "deals"], ["task", "tasks"], ["event", "calendar"], ["invoice", "invoices"], ["ticket", "tickets"], ["campaign", "campaigns"], ["product", "products"]].filter(x => on(x[1])).map(([f, m]) => [FORM[f].t().replace("New ", "").replace(/^./, c => c.toUpperCase()), FORM[f].i, "new", f]).concat([null, ["Import a list", "upload", "import", ""]]), "Add");

// Records
const say = (n, t) => A[n] = v => toast(typeof t == "function" ? t(v) : t);
A.star = v => { const p = P(v); act(p.star ? `Took the star off ${p.n}` : `Starred ${p.n}`, () => p.star = +!p.star); };
A.del = v => { const [k, id] = v.split("-"), x = by(k, id); act(`Deleted ${x.n || x.no}`, () => { D()[k] = D()[k].filter(y => y.id != id); if (S.r == v) { S.r = k; } S.tabs = (S.tabs || []).filter(t => t != v); }); };
A.rec = (v, el) => { const [k, id] = v.split("-"), f = Object.keys(KEY).find(x => KEY[x] == k); menu(el, [f && ["Edit", "edit", "new", `${f}:${id}`], ["Copy link", "link", "copylink", v], k == "contacts" && ["Add a tag", "tag", "tagit", id], k == "contacts" && ["Merge with a duplicate", "merge", "merge", id], ["Download as a file", "download", "export", v], null, ["Delete", "remove", "del", v, "bad"]].filter(x => x !== false && x !== undefined)); };
A.copylink = () => { shutMenu(); toast("Link copied"); };
A.export = () => { shutMenu(); toast("In the real app this saves a file on your computer"); };
A.tagit = v => { shutMenu(); dialog("Add a tag", `<div class="picks">${["Decision maker", "Key account", "Fast reply", "Win back", "Billing", "Referral"].map(t => bt(t, "tagset", `${v}:${t}`, "tag")).join("")}</div>`); };
A.tagset = v => { const [id, t] = v.split(":"), p = P(id); shut(); act(`Tagged ${p.n}: ${t}`, () => { if (!p.tags.includes(t)) p.tags.push(t); }); };
A.merge = v => { shutMenu(); dialog("Merge duplicates", `<p>We compare name, phone and email. You choose which details to keep.</p>${lines(D().contacts.filter(x => x.id != v).slice(0, 4).map(p => `<button class="line" data-a="merged" data-v="${v}:${p.id}">${av(p.n)}<span><b>${esc(p.n)}</b><small>${esc(p.e)}</small></span>${ic("merge")}</button>`))}`); };
A.merged = v => { const [a, b] = v.split(":"), x = P(a), y = P(b); shut(); act(`Merged ${y.n} into ${x.n}`, () => { for (const k of ["deals", "tasks", "events", "threads", "approvals", "invoices", "tickets", "files", "notes"]) D()[k].forEach(r => { if (r.p == y.id) r.p = x.id; }); D().contacts = D().contacts.filter(p => p.id != b); }); };
A.note = v => { const x = val("note"); if (!x) return $("#f-note").focus(); act("Added a note", () => D().notes.unshift({ p: +v, x, w: "You", t: "Just now" })); };
A.quick = v => { const [id, ch] = v.split(":"), x = val("note"); if (!x) return $("#f-note").focus(); sent(+id, ch, x); };
const sent = (id, ch, x) => act(`Sent to ${P(id).n} on ${ch}`, () => { let t = D().threads.find(t => t.p == id && t.ch == ch); if (!t) D().threads.unshift(t = { id: nid("threads"), p: id, ch, sub: x.slice(0, 40), un: 0, o: 1, st: "open", m: [] }); t.m.push(["out", x, "Just now"]); t.un = 0; P(id).last = 0; });
A.call = v => { const p = P(v); dialog(`Call ${esc(p.n)}`, `<div class="calling">${av(p.n, "l")}<b>${esc(p.p)}</b><small>It is ${esc(p.time)} there. Local time is checked before each call.</small></div><p><b>How did it go?</b></p><div class="picks">${[["Talked", "call"], ["No answer", "skip"], ["Left a voicemail", "mic"], ["Call back later", "snooze"]].map(([t, i]) => bt(t, "called", `${p.id}:${t}`, i)).join("")}</div>${field(["cn", "Note", "area", "What did you agree?"])}`); };
A.called = v => { const [id, t] = v.split(":"), x = val("cn"); shut(); act(`Logged a call with ${P(id).n}: ${t}`, () => { D().notes.unshift({ p: +id, x: `Call: ${t}${x ? ". " + x : ""}`, w: "You", t: "Just now" }); P(id).last = 0; if (t == "Call back later") D().tasks.unshift({ id: nid("tasks"), n: `Call ${P(id).n} again`, p: +id, d: 1, t: "", o: 1, k: "call", pr: 0, done: 0, list: "Sales" }); }); };
A.reach = v => { const [id, ch] = v.split(":"), t = D().threads.find(t => t.p == id && t.ch == ch); if (t) return go("inbox-" + t.id); dialog(`Message ${esc(P(id).n)}`, field(["note", ch, "area", "Write your message"]), bt("Cancel", "shut") + bt("Send", "quickd", v, "send", "pri")); };
A.quickd = v => { const x = val("note"), [id, ch] = v.split(":"); if (!x) return $("#f-note").focus(); shut(); sent(+id, ch, x); };

// Deals
A.move = v => { const [id, s] = v.split(":"), d = by("deals", id), n = D().stages[s][0]; shut(); if (d.st == s) return; act(`Moved ${d.n} to ${n}`, () => { d.st = +s; d.age = 0; }); if (n == "Won") cheer(d); };
A.mv = (v, el) => menu(el, D().stages.map((s, i) => [s[0], i == by("deals", v).st ? "check" : s[0] == "Won" ? "trophy" : s[0] == "Lost" ? "close" : "right", "move", `${v}:${i}`]), "Move to");
const cheer = d => dialog("Deal won", `<div class="cheer">${ic("trophy", 72)}<h3>${esc(d.n)}</h3><p class="big">${cash(d.a, d.cur)}</p><p>That brings this month to ${cash(sum(D().deals.filter(x => D().stages[x.st][0] == "Won")))}. Want the usual next steps?</p></div>`, bt("Later", "shut") + bt("Create the invoice", "wonin", d.id, "invoice", "pri"));
A.wonin = v => { const d = by("deals", v); shut(); act(`Created a draft invoice for ${d.n}`, () => { let n = 207; while (D().invoices.some(i => i.no == "INV-" + n)) n++; D().invoices.unshift({ id: nid("invoices"), no: "INV-" + n, k: "Invoice", p: d.p, co: d.co, a: d.a, cur: d.cur, st: "Draft", d: 14, items: [[d.n, 1, d.a]] }); }); go("invoices-" + D().invoices[0].id); toast("Draft invoice created", 1); };

// Tasks
A.done = v => { const t = by("tasks", v); act(t.done ? `Reopened ${t.n}` : `Done: ${t.n}`, () => t.done = +!t.done); };
A.snz = (v, el) => menu(el, [["Later today", "clock", 0], ["Tomorrow", "sun", 1], ["Next week", "calendar", 7]].map(([t, i, d]) => [t, i, "snzto", `${v}:${d}`]), "Move to");
A.snzto = v => { const [id, d] = v.split(":"), t = by("tasks", id); shutMenu(); act(`Moved ${t.n} to ${wl(+d)}`, () => t.d = +d); };
A.addtask = () => { const x = val("qt"); if (!x) return $("#f-qt").focus(); const d = /tomorrow|kal\b/i.test(x) ? 1 : 0; act("Added a task", () => D().tasks.unshift({ id: nid("tasks"), n: x, p: 0, d, t: "", o: 1, k: "task", pr: 0, done: 0, list: "Sales" })); $("#f-qt").value = ""; };

// Approvals: the switch
A.approve = v => { const a = by("approvals", v); if (a.st != "waiting") return; back = JSON.stringify(D()); a.st = "sending"; render(); toast(`${a.k == "deals" ? "Changing" : "Sending"} in 5 seconds`, 1); waiting = setTimeout(() => { const b = by("approvals", v); if (!b || b.st != "sending") return; back = null; b.st = "sent"; D().log.unshift(["You", `approved: ${b.t}`, "Just now"]); if (b.k == "deals") by("deals", 2) && (by("deals", 2).st = 2); if (/email|chat/.test(b.k)) { const ch = b.k == "chat" ? "WhatsApp" : "Email"; const t = D().threads.find(t => t.p == b.p && t.ch == ch); if (t) { t.m.push(["out", b.body, "Just now"]); t.un = 0; } } render(); toast(b.k == "deals" ? "Changed" : `Done through ${esc(b.app)} (sample, nothing left this page)`); }, 5000); };
A.skipit = v => { const a = by("approvals", v); act(`Skipped: ${a.t}`, () => a.st = "skipped"); };
A.redo = v => { const a = by("approvals", v); act(`Asked for a shorter version`, () => { a.body = a.body.split("\n").filter(Boolean).slice(0, 3).join("\n"); }); };
A.reopen = v => { const a = by("approvals", v); act(`Back to waiting: ${a.t}`, () => a.st = "waiting"); };
A.editap = v => { const a = by("approvals", v); dialog("Edit before it goes out", field(["body", "Message", "area", "", a.body]), bt("Cancel", "shut") + bt("Save", "saveap", v, "check", "pri")); $("#f-body").rows = 10; };
A.saveap = v => { const x = val("body"); shut(); act("Edited the draft", () => by("approvals", v).body = x); };
const flip = a => a.st == "waiting" ? `<button class="flip" data-a="approve" data-v="${a.id}"><i>${ic("check", 18)}</i><span>${a.v}</span></button>` : a.st == "sending" ? `<button class="flip on" data-a="undo"><span>Undo</span><i>${ic("undo", 18)}</i></button>` : `<span class="fin">${ic(a.st == "sent" ? "check" : "skip", 18)}${a.st == "sent" ? "Done" : "Skipped"}</span>`;
const readit = a => a.st == "waiting" ? bt("Read and approve", "go", "approvals-" + a.id, "approvals", "pri") : flip(a);
const apCard = (a, full = 1) => { const p = P(a.p); return `<article class="ap ${a.st}"><header><span class="tile">${ic(a.k, 22)}</span><div><h2>${esc(a.t)}</h2><p>${esc(a.why)}</p></div></header>${kv([["To", `${p ? esc(p.n) + ", " : ""}${esc(a.to)}`], ["Through", esc(a.app)], ["Subject", esc(a.sub)]])}<div class="letter">${esc(a.body).replace(/\n/g, "<br>")}</div>${full ? `<details><summary>What the assistant looked at</summary><ul>${a.used.map(u => `<li>${esc(u)}</li>`).join("")}</ul></details>` : ""}<footer>${flip(a)}${a.st == "waiting" ? bt("Edit", "editap", a.id, "edit") + (full && /email|chat/.test(a.k) ? bt("Shorter", "redo", a.id, "refresh") : "") + bt("Skip", "skipit", a.id, "skip", "ghost") : a.st == "skipped" ? bt("Bring back", "reopen", a.id, "undo") : ""}</footer></article>`; };

// Inbox
A.reply = v => { const x = $("#f-re").value.trim(); if (!x) return $("#f-re").focus(); $("#f-re").value = ""; act("Reply sent", () => { const t = by("threads", v); t.m.push(["out", x, "Just now"]); t.un = 0; }); };
A.suggest = v => { const t = by("threads", v), a = D().approvals.find(a => a.p == t.p && /email|chat/.test(a.k)); $("#f-re").value = a?.body || `Hello ${P(t.p).n.split(" ")[0]}, thank you for your message. I will come back to you today with a clear answer.`; $("#f-re").focus(); };
A.saved = (v, el) => menu(el, [["Thank you", "Thank you for your message. I will reply with details today."], ["Ask for a call", "Can we talk for ten minutes today? Please tell me a time that suits you."], ["Share price list", "Our price list is attached. Tell me which items you need."]].map(([t, x]) => [t, "quote", "paste", x]), "Saved replies");
A.paste = v => { shutMenu(); $("#f-re").value = v; $("#f-re").focus(); };
A.thdone = v => { const t = by("threads", v); act(t.st == "done" ? "Reopened the conversation" : "Closed the conversation", () => { t.st = t.st == "done" ? "open" : "done"; t.un = 0; }); };
A.assign = (v, el) => menu(el, D().team.map(t => [esc(t.n), "person", "assignto", `${v}:${t.id}`]), "Give to");
A.assignto = v => { const [id, o] = v.split(":"); shutMenu(); act(`Given to ${who(o)}`, () => by("threads", id).o = +o); };
A.attach = () => dialog("Attach a file", lines(D().files.map(f => `<button class="line" data-a="attached" data-v="${esc(f.n)}">${ic(f.k, 24)}<span><b>${esc(f.n)}</b><small>${esc(f.size)}</small></span></button>`)));
A.attached = v => { shut(); toast(`Attached ${esc(v)}`); };
const CH = { WhatsApp: "chat", Email: "email", "Text message": "phone", "Website form": "form", Call: "call" };
const convo = t => `<div class="msgs" data-k="msgs" data-end>${t.m.map(m => `<div class="msg ${m[0]}"><p>${esc(m[1]).replace(/\n/g, "<br>")}</p><small>${m[0] == "out" ? "You, " : ""}${esc(m[2])}</small></div>`).join("")}</div>${(a => a ? `<div class="ready">${ic(D().agent, 20)}<span>A reply is written and waiting for you.</span>${readit(a)}</div>` : "")(wait().find(a => a.p == t.p && CH[t.ch] == a.k))}<form class="reply" data-re="${t.id}"><textarea id="f-re" rows="3" aria-label="Reply" placeholder="Reply on ${lo(t.ch) == "call" ? "email" : t.ch}"></textarea><div>${ib("Attach a file", "attach", "", "attach")}${ib("Saved replies", "saved", "", "quote")}${bt("Suggest a reply", "suggest", t.id, "assistant", "ghost")}<span class="sp"></span>${bt("Send", "reply", t.id, "send", "pri")}</div></form>`;

// The rest of the modules
A.paid = v => { const i = by("invoices", v); act(i.k == "Quote" ? `${i.no} accepted` : `${i.no} marked as paid`, () => i.st = i.k == "Quote" ? "Accepted" : "Paid"); };
A.sendinv = v => { const i = by("invoices", v); act(`Sent ${i.no} to ${P(i.p)?.n}`, () => i.st = i.k == "Quote" ? "Sent" : "Due"); };
A.toinv = v => { const q = by("invoices", v); act(`Turned ${q.no} into an invoice`, () => { let n = 207; while (D().invoices.some(i => i.no == "INV-" + n)) n++; D().invoices.unshift({ ...q, items: q.items, id: nid("invoices"), no: "INV-" + n, k: "Invoice", st: "Draft", d: 14 }); }); };
A.paylink = v => { const i = by("invoices", v); act(`Drafted a payment link for ${i.no}`, () => D().approvals.unshift({ id: nid("approvals"), k: "card", p: i.p, t: `Payment link for ${cash(i.a, i.cur)}`, why: `You asked for a link for ${i.no}.`, to: P(i.p).e, body: `Amount: ${cash(i.a, i.cur)}\nFor: ${i.no}\nLink stops working in 7 days`, app: i.cur == "INR" ? "Razorpay" : "Stripe", v: "Approve and create link", st: "waiting", used: [i.no] })); };
A.solve = v => { const t = by("tickets", v); act(t.st == "Solved" ? `Reopened ticket ${t.no}` : `Solved ticket ${t.no}`, () => { t.st = t.st == "Solved" ? "Open" : "Solved"; t.due = t.st == "Solved" ? "Done" : "1 day"; }); };
A.camp = v => { const c = by("campaigns", v), n = { Draft: "Scheduled", Scheduled: "Draft", Live: "Paused", Paused: "Live", Sent: "Draft" }[c.st]; act(`${c.n} is now ${lo(n)}`, () => c.st = n); };
A.auto = v => { const a = by("automations", v); act(`${a.on ? "Paused" : "Turned on"} ${a.n}`, () => a.on = +!a.on); };
A.test = v => { let i = 0; const l = document.querySelectorAll(".flow li"); const n = () => { l.forEach((e, j) => e.classList.toggle("hit", j == i)); if (i++ < l.length) setTimeout(n, 550); else toast("Test finished. Every step passed, nothing was sent."); }; n(); };
const STEP = [["approvals", "You", "Approve, edit or skip"], ["clock", "Wait", "2 days"], ["filter", "Only if", "The customer has not replied"], ["email", "Email", "Send a message"], ["chat", "WhatsApp", "Send a message"], ["task", "Add", "A task for the owner"], ["deals", "Move", "The deal to another stage"], ["tag", "Tag", "The contact"], ["team", "Tell", "The team channel"], ["hermes", "Assistant", "Writes or decides something"]];
A.addstep = (v, el) => menu(el, STEP.map((s, i) => [`${s[1]}: ${lo(s[2])}`, s[0], "stepin", `${v}:${i}`]), "Add a step");
A.stepin = v => { const [id, at, i] = v.split(":"); shutMenu(); act("Added a step", () => by("automations", id).steps.splice(+at, 0, STEP[i])); };
A.stepout = v => { const [id, at] = v.split(":"); act("Removed a step", () => by("automations", id).steps.splice(+at, 1)); };
A.newauto = v => { act("Created an automation", () => D().automations.unshift({ id: nid("automations"), n: v || "New automation", on: 0, runs: 0, last: "Never", steps: [["inbox", "When", "A new enquiry arrives on any channel"], ["approvals", "You", "Approve, edit or skip"]] })); go("automations-" + D().automations[0].id); toast("Created. Add steps, then turn it on.", 1); };
const flow = a => `<ol class="flow">${a.steps.map((s, i) => `<li><span class="tile">${ic(s[0] == "hermes" ? D().agent : s[0], 22)}</span><div><b>${esc(s[1])}</b><p>${esc(s[2])}</p></div>${i ? ib("Remove this step", "stepout", `${a.id}:${i}`, "close") : ""}<button class="plus" data-a="addstep" data-v="${a.id}:${i + 1}" aria-label="Add a step here" data-tip="Add a step here">${ic("add", 16)}</button></li>`).join("")}</ol>`;
A.app = v => { const a = by("apps", v); dialog(esc(a.n), `<div class="appd"><span class="tile big">${ic(a.ic, 34)}</span><p>${esc(a.does)}.</p></div>${kv([["What it is given", esc(a.given)], ["What it never gets", "Your full contact list, deals or notes"], ["Goes through", "Swytchcode"], ["Status", a.on ? "Connected" : "Not connected"]])}${a.on ? "" : `<p class="hint">${ic("lock", 18)} You sign in on ${esc(a.n)}'s own page. SwytchFlow never sees your password.</p>`}`, (a.on ? bt("Disconnect", "appoff", v, "close") : bt("Cancel", "shut")) + (a.on ? bt("Send a test", "apptest", a.n, "refresh", "pri") : bt("Connect", "appon", v, "link", "pri"))); };
A.appon = v => { const a = by("apps", v); shut(); act(`Connected ${a.n}`, () => a.on = 1); };
A.appoff = v => { const a = by("apps", v); shut(); act(`Disconnected ${a.n}`, () => a.on = 0); };
A.apptest = v => { shut(); toast(`${esc(v)} answered. The connection works.`); };
A.import = () => { shutMenu(); dialog("Bring in your contacts", `<div class="picks big">${[["Spreadsheet or CSV", "sheet"], ["Google contacts", "contacts"], ["Another CRM", "database"], ["Phone contacts", "phone"]].map(([t, i]) => bt(t, "import2", t, i)).join("")}</div>`); };
A.import2 = v => dialog("Match the columns", `<p>${esc(v)}: 214 people found. We guessed what each column means.</p><table class="tb"><thead><tr><th>In your list</th><th>Goes to</th></tr></thead><tbody>${[["Customer", "Full name"], ["Mobile", "Phone"], ["Mail ID", "Email"], ["Firm", "Company"]].map(([a, b], i) => `<tr><td>${a}</td><td><select id="im-${i}" aria-label="${a} goes to">${opt(["Full name", "Phone", "Email", "Company", "Skip this"], b)}</select></td></tr>`).join("")}</tbody></table><p class="hint">${ic("merge", 18)} 6 look like duplicates. You can merge them after the import.</p>`, bt("Back", "import") + bt("Import 214 people", "import3", "", "upload", "pri"));
A.import3 = () => { shut(); toast("Imported 214 people (sample, your list is unchanged)"); };
A.bulk = v => { const [k, what] = v.split(":"), ids = S.pick || []; if (what == "none") S.pick = [], render(); else if (what == "del") act(`Deleted ${ids.length}`, () => { D()[k] = D()[k].filter(x => !ids.includes(x.id)); S.pick = []; }); else { S.pick = []; render(); toast(what == "tag" ? `Tagged ${ids.length}` : what == "mail" ? "Opened a campaign draft for them" : `Exported ${ids.length}`); } };
A.pick = v => { S.pick ||= []; S.pick = S.pick.includes(+v) ? S.pick.filter(x => x != v) : [...S.pick, +v]; render(); };
A.pref = v => { D().prefs[v] = +!D().prefs[v]; render(); toast("Saved"); };
A.mod = v => act(`${on(v) ? "Hid" : "Showed"} ${w(v)}`, () => D().off = on(v) ? [...D().off, v] : D().off.filter(x => x != v));
A.word = v => { const n = $("#w-" + v).value.trim(); if (n && n != w(v)) act(`${w(v)} is now called ${n}`, () => D().words[v] = [n, n.replace(/ies$/, "y").replace(/s$/, "")]); else toast("Type a new name first"); };
A.kind = v => { const k = KINDS[v]; act(`Set up for: ${lo(k[0])}`, () => { D().kind = v; D().words = k[2]; D().off = [...k[3]]; }); };
A.theme = v => { D().look.theme = v; if (!v) delete document.documentElement.dataset.theme; render(); };
A.flipdark = () => A.theme(getComputedStyle(document.documentElement).getPropertyValue("--dk").trim() == "1" || document.documentElement.dataset.theme == "dark" || (!document.documentElement.dataset.theme && matchMedia("(prefers-color-scheme:dark)").matches) ? "light" : "dark");
A.size = v => { D().look.size = v; render(); };
A.curr = v => { D().cur = v; render(); toast(`Totals now show in ${v}`); };
A.agent = v => { D().agent = v; render(); toast(`${AGENTS[v][0]} is now your assistant`); };
A.care = v => { D().care = +v; render(); toast("Saved"); };
A.skill = v => { const s = by("skills", v); act(`${s.on ? "Turned off" : "Turned on"} ${lo(s.n)}`, () => s.on = +!s.on); };
A.rule = v => { const [id, x] = v.split(":"); by("rules", id).v = +x; render(); toast("Rule saved"); };
A.stagex = v => { const n = D().stages[v][0]; if (D().deals.some(d => d.st == v)) return toast(`Move the deals out of ${esc(n)} first`); act(`Removed the stage ${n}`, () => { D().stages.splice(v, 1); D().deals.forEach(d => { if (d.st > v) d.st--; }); }); };
A.fieldx = v => act("Removed the field", () => D().fields.splice(v, 1));
A.widget = v => act(D().widgets.includes(v) ? "Removed from Today" : "Added to Today", () => D().widgets = D().widgets.includes(v) ? D().widgets.filter(x => x != v) : [...D().widgets, v]);
A.upload = () => toast("In the real app this opens your files");
A.plan = () => toast("Plans are not decided yet. This is only a placeholder.");
A.bell = (v, el) => { menu(el, D().bell.map(b => [esc(b[1]), b[0], "go", b[2], b[3] ? "new" : ""]).concat([null, ["Mark all as read", "check", "read", ""], ["Choose what you hear about", "settings", "go", "prefs-alerts"]]), "Notifications"); };
A.read = () => { D().bell.forEach(b => b[3] = 0); shutMenu(); render(); };
A.me = (v, el) => menu(el, [["Your business", "company", "go", "prefs-business"], ["Light or dark", "moon", "flipdark"], ["Set up again", "refresh", "ob", "0"], ["Shortcuts", "keyboard", "keys"], ["Help", "help", "helpme"], null, ["Start the sample over", "undo", "reset"]], esc(D().biz));
A.reset = () => { S.db = seed(); S.f = {}; S.tabs = []; go("today"); toast("The sample is back to the start"); };
A.keys = () => dialog("Shortcuts", kv([["Find anything", "<kbd>Ctrl</kbd> <kbd>K</kbd>"], ["Add something", "<kbd>N</kbd>"], ["Go to Today", "<kbd>G</kbd> <kbd>T</kbd>"], [`Go to ${w("deals")}`, "<kbd>G</kbd> <kbd>D</kbd>"], ["Go to Inbox", "<kbd>G</kbd> <kbd>I</kbd>"], ["Go to Approvals", "<kbd>G</kbd> <kbd>A</kbd>"], ["Close", "<kbd>Esc</kbd>"]]));
A.helpme = () => dialog("Help", lines([["Take the tour again", "play", "ob", "0"], ["Shortcuts", "keyboard", "keys", ""], ["How approvals work", "approvals", "go", "approvals"], ["What Swytchcode sees", "engine", "go", "apps-engine"]].map(([t, i, a, v]) => `<button class="line" data-a="${a}" data-v="${v}">${ic(i, 24)}<span><b>${t}</b></span>${ic("right")}</button>`)));

// Find anything
const hits = q => { const l = [], m = s => lo(String(s)).includes(lo(q));
  for (const k in MOD) if ((on(k) || FIXED.includes(k)) && m(w(k))) l.push([w(k), "Go to", MOD[k][1], "go", k]);
  for (const f in FORM) if (!FORM[f].quiet && m(FORM[f].t())) l.push([FORM[f].t(), "Add", FORM[f].i, "new", f]);
  if (q) { D().contacts.forEach(p => m(p.n + p.e + p.p) && l.push([p.n, CO(p.co)?.n || w1("contacts"), "person", "go", "contacts-" + p.id])); D().companies.forEach(c => m(c.n) && l.push([c.n, c.city, "company", "go", "companies-" + c.id])); D().deals.forEach(d => m(d.n) && l.push([d.n, cash(d.a, d.cur), "deals", "go", "deals-" + d.id])); D().invoices.forEach(i => m(i.no) && l.push([i.no, i.st, "invoice", "go", "invoices-" + i.id])); D().files.forEach(f => m(f.n) && l.push([f.n, f.size, f.k, "go", "files-" + f.id])); }
  return l.slice(0, 9); };
const hitList = q => hits(q).map(h => `<button class="line" data-a="${h[3]}" data-v="${h[4]}">${ic(h[2], 22)}<span><b>${esc(h[0])}</b></span><small>${esc(h[1])}</small></button>`).join("") + (q ? `<button class="line" data-a="askq" data-v="${esc(q)}">${ic("assistant", 22)}<span><b>Ask the assistant: ${esc(q)}</b></span></button>` : "");
A.find = () => { dialog("Find anything", `<input id="f-find" type="search" placeholder="A name, a phone number, a page or an action" autocomplete="off"><div class="lines" id="hits">${hitList("")}</div>`, "", "find"); };
A.askq = v => { shut(); ask(v); };

// The assistant: a few honest canned answers, enough to feel the flow
const ask = q => {
  if (!q.trim()) return;
  D().chat.push({ who: "me", x: q }, { who: "ai", busy: 1, steps: [], x: "" }); X.opened?.(); render();
  const c = D().chat.at(-1), t = lo(q); let r;
  const draft = o => { const a = { id: nid("approvals"), st: "waiting", used: ["Your message"], why: "You asked for this.", ...o }; D().approvals.unshift(a); return a.id; };
  const p = D().contacts.find(p => t.includes(lo(p.n.split(" ")[0]))) || P(1) || D().contacts[0], f = p.n.split(" ")[0];
  if (/meet|call|invite|book/.test(t)) r = { steps: [`Found ${p.n}`, "Checked your free times", "Wrote an invite"], x: `I found a free slot tomorrow at 12:00 and wrote an invite for ${p.n}. It goes out only if you approve it.`, mk: () => draft({ k: "meeting", p: p.id, t: `Call with ${p.n}`, to: p.e, body: `Call, 30 minutes\nTomorrow 12:00, Kolkata time\nGuests: ${p.n}, you`, app: "Google Calendar", v: "Approve and invite" }) };
  else if (/follow|write|email|reply|remind|mail|likh/.test(t)) r = { steps: [`Read your last messages with ${p.n}`, "Checked open deals", "Wrote a draft"], x: `Here is a short follow-up for ${p.n}. Change anything you like, then approve it.`, mk: () => draft({ k: "email", p: p.id, t: `Follow-up to ${p.n}`, to: p.e, sub: "Checking in", body: `Hello ${f},\n\nI wanted to check whether you had time to look at what I sent. Is there anything you would like me to change?\n\nWarm regards`, app: "Gmail", v: "Approve and send" }) };
  else if (/late|owe|unpaid|invoice|paid|paisa/.test(t)) { const l = D().invoices.filter(i => i.st == "Overdue"); r = { steps: ["Checked all invoices"], x: l.length ? `${pl(l.length, "invoice is", "invoices are")} late: ${l.map(i => `${i.no}, ${cash(i.a, i.cur)}, ${P(i.p)?.n || ""}`).join("; ")}.` : "No invoice is late.", to: ["Open invoices", "invoices"] }; }
  else if (/deal|pipeline|sale|forecast|kitna|report/.test(t)) r = { steps: ["Added up open deals"], x: `You have ${live().length} open ${lo(w("deals"))} worth ${cash(sum(live()))}. Weighted by stage, expect about ${cash(sum(live(), d => base(d) * D().stages[d.st][1] / 100))}.`, to: ["Open the board", "deals"] };
  else if (/task|todo|today|first|aaj/.test(t)) { const l = D().tasks.filter(x => !x.done && x.d <= 0); r = { steps: ["Read your task list"], x: l.length ? `${pl(l.length, "task")} for today or earlier. First: ${l.sort((a, b) => a.d - b.d)[0].n}.` : "Nothing is due today.", to: ["Open tasks", "tasks"] }; }
  else r = { steps: [], x: "This is a mockup, so I only know a few answers. Try: write a follow-up to Oliver, book a call with Kavya, which invoices are late, or how is my pipeline." };
  setTimeout(() => { c.busy = 0; Object.assign(c, { steps: r.steps, x: r.x, to: r.to }); const y = D().chat.at(-1); y.busy = 0; Object.assign(y, { steps: r.steps, x: r.x, to: r.to, ap: r.mk?.() }); render(); }, 1100);
};
A.ask = v => { if (v) return ask(v); const e = $("#f-ask"); const q = e.value; e.value = ""; ask(q); };
A.newchat = () => { D().chat = []; render(); };
const TRY = ["Write a follow-up to Oliver", "Which invoices are late?", "Book a call with Kavya", "How is my pipeline?"];
const chat = (cards = 1) => `<div class="chat" data-k="chat" data-end>${D().chat.length ? D().chat.map(c => c.who == "me" ? `<div class="me"><p>${esc(c.x)}</p></div>` : `<div class="ai">${c.busy ? `<p class="busy">${ic(D().agent, 20)} Working on it<i></i><i></i><i></i></p>` : `${c.steps?.length ? `<details><summary>${pl(c.steps.length, "step")}</summary><ul>${c.steps.map(s => `<li>${esc(s)}</li>`).join("")}</ul></details>` : ""}<p>${esc(c.x).replace(/\n/g, "<br>")}</p>${c.ap && by("approvals", c.ap) ? cards ? apCard(by("approvals", c.ap), 0) : `<div class="mini">${ic(by("approvals", c.ap).k, 20)}<b>${esc(by("approvals", c.ap).t)}</b>${readit(by("approvals", c.ap))}</div>` : ""}${c.to ? bt(c.to[0], "go", c.to[1], "right") : ""}`}</div>`).join("") : empty(D().agent, `Ask ${AGENTS[D().agent][0]}`, "It can write, plan and look things up. Anything that leaves your computer waits for you.")}</div>`;
const askbox = () => `<form class="askbox" data-ask><textarea id="f-ask" rows="1" aria-label="Ask the assistant" placeholder="Ask, or tell it what to do"></textarea><button class="ib pri" data-a="ask" aria-label="Send" type="button">${ic("send")}</button></form>`;
const tries = () => `<div class="tries">${TRY.map(t => `<button data-a="ask" data-v="${t}">${t}</button>`).join("")}</div>`;

// Events
document.addEventListener("click", e => { const b = e.target.closest("[data-a]"); if (!e.target.closest("#mn") && $("#mn").innerHTML) { shutMenu(); if (!b) return; } if (!b) return; if (e.target.closest("a,summary,select,input,textarea,label") && !e.target.matches("[data-a]")) return; const inMenu = b.closest("#mn"); const fn = A[b.dataset.a]; if (!fn) return console.error("no action", b.dataset.a); if (inMenu) shutMenu(); fn(b.dataset.v, b); });
document.addEventListener("submit", e => { e.preventDefault(); if (e.target.matches("[data-form]")) A.save(); if (e.target.matches("[data-ask]")) A.ask(); if (e.target.matches("[data-re]")) A.reply(e.target.dataset.re); if (e.target.matches("[data-qt]")) A.addtask(); });
document.addEventListener("input", e => { const t = e.target; if (t.id == "f-find") $("#hits").innerHTML = hitList(t.value); if (t.dataset.q) { S.f[t.dataset.q] = t.value; render(); } });
document.addEventListener("change", e => { const t = e.target; if (t.dataset.sel) { S.f[t.dataset.sel] = t.value; render(); } if (t.dataset.pickc) A.pick(t.dataset.pickc); });
let g = 0;
document.addEventListener("keydown", e => {
  const typing = e.target.matches?.("input,textarea,select");
  if (e.key == "Escape") { if ($("#mn").innerHTML) return shutMenu(); if ($("#ov").innerHTML) return shut(); return X.esc?.(); }
  if ((e.ctrlKey || e.metaKey) && lo(e.key) == "k") { e.preventDefault(); return A.find(); }
  if (e.target.id == "f-ask" && e.key == "Enter" && !e.shiftKey) { e.preventDefault(); return A.ask(); }
  if (e.target.id == "f-find" && e.key == "Enter") { e.preventDefault(); return $("#hits button")?.click(); }
  const box = e.target.closest?.(".menu,.find"); if (box && /^Arrow(Up|Down)$/.test(e.key)) { e.preventDefault(); const l = [...box.querySelectorAll("input,.line,[role=menuitem]")], i = l.indexOf(document.activeElement); l[(i + (e.key == "ArrowDown" ? 1 : l.length - 1)) % l.length].focus(); return; }
  if (e.key == "Tab" && $("#ov .dlg")) { const l = [...$("#ov .dlg").querySelectorAll("button:not([hidden]),input,select,textarea,summary")], a = l[0], z = l.at(-1); if (e.shiftKey ? document.activeElement == a : document.activeElement == z) { e.preventDefault(); (e.shiftKey ? z : a).focus(); } return; }
  if (typing || e.ctrlKey || e.metaKey || e.altKey || $("#ov").innerHTML || S.ob != null) return;
  if (g && Date.now() - g < 900) { g = 0; const r = { t: "today", d: "deals", i: "inbox", a: "approvals", c: "contacts" }[e.key]; if (r) return go(r); }
  if (e.key == "g") g = Date.now(); if (e.key == "/") { e.preventDefault(); A.find(); } if (e.key == "n") { const b = $("[data-a=create]"); b && A.create("", b); }
});
let drag;
document.addEventListener("dragstart", e => { const c = e.target.closest?.("[data-drag]"); if (!c) return; drag = c.dataset.drag; e.dataTransfer.setData("text/plain", drag); e.dataTransfer.effectAllowed = "move"; setTimeout(() => c.classList.add("held")); });
document.addEventListener("dragover", e => { const c = e.target.closest?.("[data-drop]"); if (!c || !drag) return; e.preventDefault(); document.querySelectorAll(".over").forEach(x => x != c && x.classList.remove("over")); c.classList.add("over"); });
document.addEventListener("dragend", () => { drag = null; document.querySelectorAll(".over,.held").forEach(x => x.classList.remove("over", "held")); });
document.addEventListener("drop", e => { const c = e.target.closest?.("[data-drop]"); if (!c || !drag) return; e.preventDefault(); const d = drag, [a, i] = d.split("-"), t = c.dataset.drop; drag = null; if (a == "deals") A.move(`${i}:${t}`); if (a == "w") act("Changed the order", () => { const l = D().widgets.filter(x => x != i); l.splice(l.indexOf(t) < 0 ? l.length : l.indexOf(t), 0, i); D().widgets = l; }); });
const tip = e => { const t = e.target.closest?.("[data-tip]"), b = $("#tip"); if (!t) return b.hidden = true; b.textContent = t.dataset.tip; b.hidden = false; const r = t.getBoundingClientRect(); b.style.left = Math.max(6, Math.min(r.left + r.width / 2 - b.offsetWidth / 2, innerWidth - b.offsetWidth - 6)) + "px"; b.style.top = (r.top > 40 ? r.top - b.offsetHeight - 6 : r.bottom + 6) + "px"; };
document.addEventListener("pointerover", tip); document.addEventListener("focusin", e => e.target.matches(":focus-visible") && tip(e)); document.addEventListener("pointerdown", () => $("#tip").hidden = true);
addEventListener("popstate", () => { S.r = location.hash.slice(1) || "today"; if (!MOD[split(S.r)[0]]) S.r = "today"; S.nav = 1; shut(); render(); });
const boot = d => { if (d?.db) Object.assign(S, d); const h = location.hash.slice(1); if (MOD[split(h)[0]]) S.r = h; window.claude?.hot?.snapshot?.(() => ({ db: S.db, r: S.r, f: S.f, ob: S.ob, tabs: S.tabs, dock: S.dock })); render(); };
const start = () => window.claude?.hot?.ready ? window.claude.hot.ready(boot) : boot(window.claude?.hot?.data ?? {});
