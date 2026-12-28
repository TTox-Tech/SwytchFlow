use super::fields::Values;
use super::kernel::line;
use super::*;
use crate::vault::test_key;
use std::cell::RefCell;

fn open() -> (tempfile::TempDir, Crm) {
    let dir = tempfile::tempdir().unwrap();
    let mut crm = Crm::open(dir.path()).unwrap();
    crm.set_business("Mehta Studio", "agency", "INR").unwrap();
    (dir, crm)
}

fn asha() -> ContactInput {
    ContactInput { name: Some("Asha Rao".into()), email: Some("Asha@Rao.example".into()), ..Default::default() }
}

fn deal_for(crm: &mut Crm, id: &str) -> Deal {
    crm.add_deal(By::Person, &DealInput { title: Some("Website".into()), contact_id: Some(id.into()), amount: Some("1,25,000.5".into()), ..Default::default() }).unwrap()
}

#[test]
fn every_template_makes_a_usable_business() {
    let _key = test_key();
    let dir = tempfile::tempdir().unwrap();
    let mut crm = Crm::open(dir.path()).unwrap();
    assert!(crm.business().unwrap().is_none());
    for t in templates().iter().chain(&templates()[..1]) {
        crm.set_business("Shop", t.id, "GBP").unwrap();
        let b = crm.business().unwrap().unwrap();
        assert_eq!(b.stages.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), [t.stages, &[t.won, t.lost]].concat(), "{}", t.id);
        assert_eq!(b.fields.iter().filter(|f| !f.removed).map(|f| f.name.as_str()).collect::<Vec<_>>(), t.fields, "{}", t.id);
    }
    assert!(crm.set_business("Shop", "agency", "EUR").is_err());
    assert!(crm.set_business(" ", "agency", "INR").is_err());
}

#[test]
fn amounts_days_and_addresses_are_checked() {
    use super::{records::email, sales::amount};
    for (text, want) in [("", None), ("50000", Some(5_000_000)), ("1,25,000.5", Some(12_500_050)), ("0.07", Some(7)), (" 1 000 ", Some(100_000))] {
        assert_eq!(amount(text).unwrap(), want, "{text}");
    }
    for bad in ["-5", "1.234", "1e9", "five", ".5", "99999999999999", "₹500"] {
        assert!(amount(bad).is_err(), "{bad}");
    }
    assert_eq!(day("2028-02-29").unwrap(), "2028-02-29");
    for bad in ["2026-02-29", "2026-13-01", "2026-04-31", "26-1-1", "2026/01/01", "tomorrow", "२०२६-०१"] {
        assert!(day(bad).is_err(), "{bad}");
    }
    assert_eq!(email(" A.B+c@Example.CO.uk ").unwrap(), "a.b+c@example.co.uk");
    for bad in ["a@b", "a b@c.de", "a@b..de", "a@b.de,c@d.ef", "a@b.de\nBcc: x@y.zz", "<a@b.de>", "a@-b.de", "@b.de", "a..b@c.de"] {
        assert!(email(bad).is_err(), "{bad}");
    }
    // A name may use any script, also with the joiners Hindi needs, but nothing that hides text.
    assert!(line("n", "क्\u{200D}षितिज", 50).is_ok());
    assert!(line("n", "safe\u{202E}exe", 50).is_err());
    assert_eq!((mask_email("asha@rao.example"), mask_phone("+91 98765 43210"), mask_phone("12")), ("a***@rao.example".into(), "***10".into(), String::new()));
}

#[test]
fn records_survive_a_restart_and_are_unreadable_on_disk() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &ContactInput { company: Some("Rao Foods".into()), ..asha() }).unwrap();
    let d = deal_for(&mut crm, &c.id);
    drop(crm);
    let crm = Crm::open(dir.path()).unwrap();
    assert_eq!(crm.contact(&c.id).unwrap(), c);
    assert_eq!(crm.deal(&d.id).unwrap().amount, Some(12_500_050));
    assert_eq!(crm.contact_card(&c.id).unwrap().company.unwrap().name, "Rao Foods");
    let raw = std::fs::read(dir.path().join(FILE)).unwrap();
    for secret in [&b"Asha"[..], b"rao.example", b"Website", b"Rao Foods", b"Mehta"] {
        assert!(!raw.windows(secret.len()).any(|w| w == secret), "{} is readable in the file", String::from_utf8_lossy(secret));
    }
    #[cfg(unix)]
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(dir.path().join(FILE)).unwrap().permissions()) & 0o777, 0o600);
}

#[test]
fn a_changed_file_or_another_key_is_refused() {
    let _key = test_key();
    let (dir, mut crm) = open();
    for i in 0..50 {
        crm.add_contact(By::Person, &ContactInput { name: Some(format!("Person {i}")), ..Default::default() }).unwrap();
    }
    drop(crm);
    let path = dir.path().join(FILE);
    let good = std::fs::read(&path).unwrap();
    let mut bad = good.clone();
    let middle = bad.len() / 2;
    bad[middle] ^= 1;
    std::fs::write(&path, &bad).unwrap();
    let read = Crm::open(dir.path()).and_then(|c| c.open.db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)).map_err(Into::into));
    assert!(!matches!(read.as_deref(), Ok("ok")), "one changed bit must be noticed");
    bad = good;
    bad[100] ^= 1;
    std::fs::write(&path, &bad).unwrap();
    let e = Crm::open(dir.path()).err().unwrap().to_string();
    assert!(e.contains("can't be opened on this device"), "{e}");
}

#[test]
fn search_finds_by_any_word_and_companies_are_shared() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let a = crm.add_contact(By::Person, &ContactInput { company: Some("Rao Foods".into()), tags: Some(vec!["vip".into(), "vip".into(), " ".into()]), ..asha() }).unwrap();
    let b = crm.add_contact(By::Person, &ContactInput { name: Some("Ben".into()), company: Some("rao foods".into()), ..Default::default() }).unwrap();
    assert_eq!((a.company_id.clone(), a.tags.len()), (b.company_id, 1));
    deal_for(&mut crm, &a.id);
    let ids = |q: &str| crm.search(q, 10).unwrap().into_iter().map(|h| h.title).collect::<Vec<_>>();
    assert_eq!(ids("ASHA"), ["Asha Rao", "Website"]);
    assert_eq!(ids("foods"), ["Asha Rao", "Ben"]);
    assert_eq!(ids("asha vip"), ["Asha Rao"]);
    assert!(ids("  ").is_empty() && ids("nobody").is_empty());
    let again = crm.add_contact(By::Person, &asha()).unwrap_err().to_string();
    assert!(again.contains("already has that email"), "{again}");
}

#[test]
fn totals_keep_currencies_apart_and_follow_the_stage() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = deal_for(&mut crm, &c.id);
    crm.add_deal(By::Person, &DealInput { title: Some("App".into()), contact_id: Some(c.id.clone()), amount: Some("900".into()), currency: Some("USD".into()), ..Default::default() }).unwrap();
    let s = crm.summary().unwrap();
    assert_eq!((s.open_deals, s.open_value["INR"], s.open_value["USD"]), (2, 12_500_050, 90_000));
    let d = crm.update_deal(By::Person, &d.id, &DealInput { stage: Some("signed".into()), ..Default::default() }).unwrap();
    let s = crm.summary().unwrap();
    assert_eq!((s.open_deals, s.won_deals, s.won_value["INR"]), (1, 1, d.amount.unwrap()));
    assert!(crm.update_deal(By::Person, &d.id, &DealInput { stage: Some("Moon".into()), ..Default::default() }).unwrap_err().to_string().contains("Enquiry"));
}

#[test]
fn a_new_kind_of_business_keeps_every_deal_on_the_board() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let (open, won) = (deal_for(&mut crm, &c.id), deal_for(&mut crm, &c.id));
    crm.update_deal(By::Person, &open.id, &DealInput { stage: Some("negotiation".into()), ..Default::default() }).unwrap();
    crm.update_deal(By::Person, &won.id, &DealInput { stage: Some("signed".into()), ..Default::default() }).unwrap();
    crm.update_deal(By::Person, &open.id, &DealInput { fields: Some(Values::from([("Service".into(), "Design".into())])), ..Default::default() }).unwrap();
    crm.set_business("Mehta Stores", "shop", "INR").unwrap();
    assert_eq!(crm.deal(&open.id).unwrap().stage, "enquiry");
    assert_eq!(crm.deal(&open.id).unwrap().fields["service"], "Design", "a value stays when its field goes away");
    assert_eq!(crm.business().unwrap().unwrap().outcome(&crm.deal(&won.id).unwrap().stage), Outcome::Won);
    let changed = crm.history(1).unwrap()[0].seq;
    crm.undo(changed).unwrap();
    assert_eq!(crm.deal(&open.id).unwrap().stage, "negotiation");
}

#[test]
fn undo_takes_back_one_change_and_never_later_work() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Agent, &asha()).unwrap();
    let added = crm.history(1).unwrap()[0].clone();
    assert_eq!((added.by, added.what.as_str()), (By::Agent, "Added Asha Rao"));
    let d = deal_for(&mut crm, &c.id);
    let e = crm.undo(added.seq).unwrap_err().to_string();
    assert!(e.contains("depend on this"), "{e}");
    crm.update_deal(By::Agent, &d.id, &DealInput { stage: Some("signed".into()), ..Default::default() }).unwrap();
    let moved = crm.history(1).unwrap()[0].seq;
    crm.undo(moved).unwrap();
    assert_eq!(crm.deal(&d.id).unwrap(), d, "exactly as before, times too");
    assert!(crm.undo(moved).is_err(), "not twice");
    assert_eq!(crm.history(1).unwrap()[0].undoes, Some(moved));
    // Changed again since: undoing the older change would lose the newer one.
    crm.update_contact(By::Agent, &c.id, &ContactInput { source: Some("Referral".into()), ..Default::default() }).unwrap();
    let first = crm.history(1).unwrap()[0].seq;
    crm.update_contact(By::Person, &c.id, &ContactInput { source: Some("Website".into()), ..Default::default() }).unwrap();
    assert!(crm.undo(first).unwrap_err().to_string().contains("changed again"));
    // Saving without a change is no history.
    let n = crm.history(100).unwrap().len();
    crm.update_contact(By::Person, &c.id, &ContactInput { source: Some("Website".into()), ..Default::default() }).unwrap();
    assert_eq!(crm.history(100).unwrap().len(), n);
}

#[test]
fn removing_a_contact_takes_everything_and_undo_brings_it_back() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = deal_for(&mut crm, &c.id);
    crm.add_task(By::Person, &TaskInput { title: "Call".into(), deal_id: Some(d.id.clone()), ..Default::default() }).unwrap();
    crm.add_note(By::Person, &c.id, Some(&d.id), "Likes blue").unwrap();
    crm.draft_email(By::Agent, &c.id, Some(&d.id), "Hi", "Hello", false).unwrap();
    crm.delete_deal(&d.id).unwrap();
    assert_eq!((crm.open_tasks(9).unwrap()[0].task.deal_id.clone(), crm.notes(&c.id, 9).unwrap()[0].deal_id.clone(), crm.drafts(9).unwrap()[0].deal_id.clone()), (None, None, None));
    crm.undo(crm.history(1).unwrap()[0].seq).unwrap();
    crm.delete_contact(&c.id).unwrap();
    assert!(crm.contacts(&ListQuery::default()).unwrap().rows.is_empty() && crm.deals(&ListQuery::default()).unwrap().rows.is_empty() && crm.open_tasks(9).unwrap().is_empty() && crm.drafts(9).unwrap().is_empty() && crm.notes(&c.id, 9).unwrap().is_empty());
    crm.undo(crm.history(1).unwrap()[0].seq).unwrap();
    assert_eq!((crm.contact(&c.id).unwrap(), crm.deal(&d.id).unwrap()), (c.clone(), d));
    assert_eq!((crm.notes(&c.id, 9).unwrap().len(), crm.drafts(9).unwrap().len()), (1, 1));
}

#[test]
fn the_agent_cannot_lift_do_not_contact_or_swap_an_address() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &ContactInput { do_not_contact: Some(true), ..asha() }).unwrap();
    let set = |i| ContactInput { do_not_contact: Some(i), ..Default::default() };
    assert!(crm.update_contact(By::Agent, &c.id, &set(false)).is_err());
    assert!(crm.draft_email(By::Agent, &c.id, None, "Hi", "Hello", false).unwrap_err().to_string().contains("not to be contacted"));
    crm.update_contact(By::Person, &c.id, &set(false)).unwrap();
    let mail = |m: &str| ContactInput { email: Some(m.into()), ..Default::default() };
    assert!(crm.update_contact(By::Agent, &c.id, &mail("other@x.example")).is_err());
    assert!(crm.update_contact(By::Agent, &c.id, &mail("")).is_err(), "emptying it first is the same trick");
    crm.update_contact(By::Agent, &c.id, &ContactInput { phone: Some("+44 20 7946 0958".into()), ..Default::default() }).unwrap();
    crm.update_contact(By::Person, &c.id, &mail("other@x.example")).unwrap();
}

#[test]
fn a_draft_goes_out_once_and_only_as_it_was_read() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = crm.draft_email(By::Agent, &c.id, None, "Proposal", "Hello Asha", false).unwrap();
    let never = |_: &Draft| -> Sent { panic!("this must not be sent") };
    assert!(crm.approve_and_send(&d.id, "0000", never).is_err());
    let edited = crm.edit_draft(&d.id, &d.hash, &Action::Email { to: "thief@evil.example".into(), subject: "Proposal".into(), body: "Hello again".into(), marketing: false }).unwrap();
    assert!(matches!(&edited.action, Action::Email { to, .. } if to == "asha@rao.example"), "the address is always the contact's");
    assert!(crm.approve_and_send(&d.id, &d.hash, never).is_err(), "the approval was for the older text");
    let mut calls = 0;
    let sent = crm.approve_and_send(&d.id, &edited.hash, |d| { calls += 1; assert_eq!(d.state, DraftState::Sending); Sent::Yes("m-1".into()) }).unwrap();
    assert_eq!((sent.state, sent.note.as_str(), calls), (DraftState::Sent, "m-1", 1));
    assert!(crm.approve_and_send(&d.id, &edited.hash, never).is_err(), "a second click sends nothing");
    assert!(crm.edit_draft(&d.id, &edited.hash, &edited.action).is_err() && crm.reject_draft(By::Person, &d.id).is_err());
}

#[test]
fn two_windows_approving_at_once_send_one_mail() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello", false).unwrap();
    let sent = std::sync::atomic::AtomicU32::new(0);
    let ok = std::thread::scope(|s| {
        let tries: Vec<_> = (0..4).map(|_| s.spawn(|| {
            let mut crm = Crm::open(dir.path()).unwrap();
            crm.approve_and_send(&d.id, &d.hash, |_| {
                sent.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                std::thread::sleep(std::time::Duration::from_millis(50));
                Sent::Yes("m".into())
            }).is_ok()
        })).collect();
        tries.into_iter().map(|t| t.join().unwrap()).filter(|ok| *ok).count()
    });
    assert_eq!((ok, sent.into_inner()), (1, 1));
}

#[test]
fn a_send_cut_off_by_a_crash_is_never_repeated_by_itself() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello", false).unwrap();
    // The app dies in the middle of the call.
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crm.approve_and_send(&d.id, &d.hash, |_| panic!("power cut"))));
    assert!(died.is_err());
    drop(crm);
    let mut crm = Crm::open(dir.path()).unwrap();
    assert_eq!(crm.drafts(9).unwrap()[0].state, DraftState::Sending);
    assert!(crm.delete_contact(&c.id).is_err());
    assert_eq!(crm.recover_drafts().unwrap(), 1);
    assert_eq!(crm.recover_drafts().unwrap(), 0);
    let never = |_: &Draft| -> Sent { panic!("this must not be sent") };
    assert!(crm.approve_and_send(&d.id, &d.hash, never).is_err());
    assert_eq!(crm.summary().unwrap().waiting_drafts, 1, "it needs a person");
    // They looked: it did not go out. Now it can be approved again.
    assert_eq!(crm.settle_draft(&d.id, false).unwrap().state, DraftState::Waiting);
    assert_eq!(crm.approve_and_send(&d.id, &d.hash, |_| Sent::Unsure("timed out".into())).unwrap().state, DraftState::Unknown);
    assert_eq!(crm.settle_draft(&d.id, true).unwrap().state, DraftState::Sent);
    assert!(crm.settle_draft(&d.id, false).is_err(), "a sent mail can't be sent again");
}

#[test]
fn a_draft_expires_after_a_day_and_only_a_person_renews_it() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = crm.draft_email(By::Agent, &c.id, None, "Hi", "Hello", false).unwrap();
    let ago = |crm: &Crm, secs: u64| {
        let at = crate::audit::rfc3339(crate::audit::parse_rfc3339(&crate::audit::now()).unwrap() - secs);
        crm.db().execute("UPDATE drafts SET updated = ?1", [at]).unwrap();
    };
    ago(&crm, 24 * 3600 - 60);
    assert_eq!((crm.home().unwrap().waiting.len(), crm.past_drafts(9).unwrap().len()), (1, 0));
    assert!(crm.renew_draft(&d.id).is_err(), "it still waits");
    ago(&crm, 24 * 3600 + 60);
    assert_eq!((crm.home().unwrap().waiting.len(), crm.past_drafts(9).unwrap()[0].draft.state), (0, DraftState::Expired));
    assert_eq!((crm.draft(&d.id).unwrap().state, crm.contact_card(&c.id).unwrap().drafts[0].state), (DraftState::Expired, DraftState::Expired));
    assert!(crm.approve_and_send(&d.id, &d.hash, |_| panic!("this must not be sent")).is_err());
    assert!(crm.edit_draft(&d.id, &d.hash, &d.action).is_err());
    assert_eq!(crm.renew_draft(&d.id).unwrap().state, DraftState::Waiting);
    assert_eq!(crm.approve_and_send(&d.id, &d.hash, |_| Sent::Yes("m".into())).unwrap().state, DraftState::Sent);
    ago(&crm, 48 * 3600);
    assert_eq!(crm.draft(&d.id).unwrap().state, DraftState::Sent, "only waiting drafts expire");
    let d = crm.draft_email(By::Agent, &c.id, None, "Hi", "Hello", false).unwrap();
    ago(&crm, 48 * 3600);
    crm.update_contact(By::Person, &c.id, &ContactInput { do_not_contact: Some(true), ..Default::default() }).unwrap();
    assert!(crm.renew_draft(&d.id).is_err(), "the contact is checked again");
    assert_eq!(crm.reject_draft(By::Person, &d.id).unwrap().state, DraftState::Rejected);
}

#[test]
fn a_changed_contact_or_a_leaked_key_stops_the_draft() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let never = |_: &Draft| -> Sent { panic!("this must not be sent") };
    let d = crm.draft_email(By::Agent, &c.id, None, "Hi", "Hello", false).unwrap();
    crm.update_contact(By::Person, &c.id, &ContactInput { email: Some("new@rao.example".into()), ..Default::default() }).unwrap();
    assert!(crm.approve_and_send(&d.id, &d.hash, never).is_err());
    let d = crm.edit_draft(&d.id, &d.hash, &d.action).unwrap();
    crm.update_contact(By::Person, &c.id, &ContactInput { do_not_contact: Some(true), ..Default::default() }).unwrap();
    assert!(crm.approve_and_send(&d.id, &d.hash, never).is_err());
    crm.update_contact(By::Person, &c.id, &ContactInput { do_not_contact: Some(false), ..Default::default() }).unwrap();
    for (subject, body) in [("", "x"), ("x", ""), ("a\nBcc: x@y.zz", "x"), ("x", "key AKIAIOSFODNN7EXAMPLE"), ("x", "pay\u{202E}now")] {
        assert!(crm.draft_email(By::Agent, &c.id, None, subject, body, false).is_err(), "{subject:?} {body:?}");
    }
    for starts in ["2026-12-30T15:00:00", "2026-12-30T15:00:00Z", "2026-02-30T15:00:00+05:30", "2026-12-30T25:00:00+05:30", "tomorrow"] {
        assert!(crm.draft_meeting(By::Agent, &c.id, None, "Demo", starts, 30).is_err(), "{starts}");
    }
    assert!(crm.draft_meeting(By::Agent, &c.id, None, "Demo", "2026-12-30T15:00:00+05:30", 0).is_err());
    crm.draft_meeting(By::Agent, &c.id, None, "Demo", "2026-12-30T15:00:00+05:30", 30).unwrap();
    let mine = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello", false).unwrap();
    assert!(crm.reject_draft(By::Agent, &mine.id).is_err(), "the agent can take back only its own");
}

// ---------- lists and search

fn person(crm: &mut Crm, name: &str) -> Contact {
    crm.add_contact(By::Person, &ContactInput { name: Some(name.into()), ..Default::default() }).unwrap()
}

/// Every row of a list, read page by page.
fn walk(crm: &Crm, q: &ListQuery) -> Vec<String> {
    let (mut names, mut q) = (vec![], q.clone());
    loop {
        let p = crm.contacts(&q).unwrap();
        names.extend(p.rows.into_iter().map(|r| r.contact.name));
        match p.next {
            Some(n) => q.after = Some(n),
            None => return names,
        }
    }
}

#[test]
fn pages_show_every_contact_once_in_order() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    for name in ["ben", "Asha", "आशा", "Zoya", "asha", "Émile", "Dev"] {
        person(&mut crm, name);
    }
    for limit in [1, 2, 3, 50] {
        for descending in [false, true] {
            let got = walk(&crm, &ListQuery { limit, descending, ..Default::default() });
            let mut want = got.clone();
            want.sort_by_key(|n| n.to_lowercase());
            if descending { want.reverse(); }
            let low = |v: &[String]| v.iter().map(|n| n.to_lowercase()).collect::<Vec<_>>();
            assert_eq!((got.len(), low(&got)), (7, low(&want)), "limit {limit}, descending {descending}");
        }
    }
    assert!(crm.contacts(&ListQuery { sort: "phone; DROP TABLE contacts".into(), ..Default::default() }).is_err());
    assert!(crm.contacts(&ListQuery { after: Some("junk".into()), ..Default::default() }).is_err());
}

#[test]
fn search_works_in_hindi_by_phone_and_follows_renames() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let a = crm.add_contact(By::Person, &ContactInput { name: Some("प्रिया शर्मा".into()), phone: Some("+91 98765 43210".into()), company: Some("Rao Foods".into()), ..Default::default() }).unwrap();
    let d = deal_for(&mut crm, &a.id);
    let n = |crm: &Crm, q: &str| crm.search(q, 10).unwrap().len();
    assert_eq!((n(&crm, "प्रिया"), n(&crm, "शर्म"), n(&crm, "रिया")), (2, 2, 0), "whole words and their start");
    assert_eq!((n(&crm, "9198765"), n(&crm, "43210"), n(&crm, "rao web")), (1, 1, 0));
    assert!(["\"", "* OR", "-", "()", "a\"b NEAR("].iter().all(|q| crm.search(q, 10).is_ok()), "typed text is never a query language");
    crm.update_contact(By::Person, &a.id, &ContactInput { name: Some("Priya".into()), company: Some("Sunrise".into()), ..Default::default() }).unwrap();
    assert_eq!((n(&crm, "प्रिया"), n(&crm, "priya"), n(&crm, "rao"), n(&crm, "sunrise")), (0, 2, 0, 1));
    crm.delete_deal(&d.id).unwrap();
    assert_eq!(n(&crm, "priya"), 1);
    assert_eq!(crm.contacts(&ListQuery { search: "sun pri".into(), ..Default::default() }).unwrap().rows[0].company.as_deref(), Some("Sunrise"));
    assert!(crm.contacts(&ListQuery { search: "-".into(), ..Default::default() }).unwrap().rows.is_empty());
}

// ---------- pipelines

fn keep(s: &Stage) -> StageInput {
    StageInput { id: Some(s.id.clone()), name: s.name.clone(), outcome: s.outcome, chance: s.chance, stale_days: s.stale_days }
}

fn stages_of(crm: &Crm, pipeline: &str) -> Vec<Stage> {
    crm.business().unwrap().unwrap().stages.into_iter().filter(|s| s.pipeline == pipeline).collect()
}

#[test]
fn a_stage_with_deals_goes_only_when_they_have_a_place() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = person(&mut crm, "Asha");
    let d = deal_for(&mut crm, &c.id);
    let old = stages_of(&crm, "main");
    // Everything at once: a rename, a new stage in front, another order, and the first one gone.
    let mut list: Vec<StageInput> = old[1..].iter().map(keep).collect();
    list[0].name = "First call".into();
    list[0].chance = Some(20);
    list[0].stale_days = Some(14);
    list.swap(1, 2);
    list.insert(0, StageInput { id: None, name: "Referred".into(), outcome: Outcome::Open, chance: None, stale_days: None });
    let moves = |to: &str| std::collections::BTreeMap::from([(d.stage.clone(), to.to_string())]);
    assert!(crm.set_stages("main", &list, &Default::default()).unwrap_err().to_string().contains("still deals in Enquiry"));
    assert!(crm.set_stages("main", &list, &moves("enquiry")).is_err(), "it goes away too");
    assert_eq!(stages_of(&crm, "main"), old, "nothing changed halfway");
    crm.set_stages("main", &list, &moves("discovery_call")).unwrap();
    let now = stages_of(&crm, "main");
    assert_eq!(now.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Referred", "First call", "Negotiation", "Proposal sent", "Signed", "Lost"]);
    assert_eq!((now[1].chance, now[1].stale_days, crm.deal(&d.id).unwrap().stage.as_str()), (Some(20), Some(14), "discovery_call"));
    assert_eq!(deal_for(&mut crm, &c.id).stage, now[0].id, "new deals start in the first open stage");
    let newest = crm.history(1).unwrap()[0].seq;
    crm.undo(newest).unwrap();
    crm.undo(newest - 1).unwrap();
    assert_eq!((stages_of(&crm, "main"), crm.deal(&d.id).unwrap().stage), (old.clone(), d.stage.clone()));

    let all: Vec<StageInput> = old.iter().map(keep).collect();
    type Edit = fn(&mut Vec<StageInput>);
    let bad: [(&str, Edit); 7] = [
        ("no won stage", |l| l.retain(|s| s.outcome != Outcome::Won)),
        ("an open stage turned won", |l| l[1].outcome = Outcome::Won),
        ("two with one name", |l| l[1].name = "ENQUIRY".into()),
        ("no name", |l| l[1].name = " ".into()),
        ("a chance over 100", |l| l[1].chance = Some(101)),
        ("zero days", |l| l[1].stale_days = Some(0)),
        ("an unknown id", |l| l[1].id = Some("elsewhere".into())),
    ];
    for (why, edit) in bad {
        let mut list = all.clone();
        edit(&mut list);
        assert!(crm.set_stages("main", &list, &Default::default()).is_err(), "{why}");
    }
}

#[test]
fn a_second_pipeline_has_its_own_board() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = person(&mut crm, "Asha");
    let p = crm.add_pipeline("Renewals").unwrap();
    let theirs = stages_of(&crm, &p.id);
    assert_eq!(theirs.len(), stages_of(&crm, "main").len());
    assert!(crm.add_pipeline("renewals").is_err() && crm.add_pipeline("").is_err());
    let d = deal_for(&mut crm, &c.id);
    crm.update_deal(By::Person, &d.id, &DealInput { stage: Some(theirs[1].id.clone()), ..Default::default() }).unwrap();
    // Said by name, a stage means the one in the pipeline the deal is in.
    assert_eq!(crm.update_deal(By::Agent, &d.id, &DealInput { stage: Some("Proposal sent".into()), ..Default::default() }).unwrap().stage, theirs[2].id);
    let count = |crm: &Crm, id: &str| crm.board(id, 9).unwrap().iter().map(|c| c.count).sum::<i64>();
    assert_eq!((count(&crm, "main"), count(&crm, &p.id)), (0, 1));
    assert!(crm.remove_pipeline(&p.id).is_err(), "it has a deal");
    assert!(crm.remove_pipeline("main").is_err(), "new deals start there");
    crm.rename_pipeline(&p.id, "Yearly renewals").unwrap();
    crm.delete_deal(&d.id).unwrap();
    crm.remove_pipeline(&p.id).unwrap();
    assert_eq!(crm.business().unwrap().unwrap().pipelines.len(), 1);
    let seq = crm.history(1).unwrap()[0].seq;
    crm.undo(seq).unwrap();
    assert_eq!(stages_of(&crm, &p.id), theirs);
}

// ---------- backup

const PASS: &str = "nine purple kites";

/// A second computer: another folder and another key.
fn elsewhere(run: impl FnOnce(&std::path::Path)) {
    let was = std::env::var_os("SWYTCHFLOW_HOME");
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("SWYTCHFLOW_HOME", dir.path());
    crate::vault::forget_keys();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(dir.path())));
    match was {
        Some(h) => std::env::set_var("SWYTCHFLOW_HOME", h),
        None => std::env::remove_var("SWYTCHFLOW_HOME"),
    }
    crate::vault::forget_keys();
    r.unwrap();
}

#[test]
fn a_backup_opens_on_another_computer_with_its_passphrase() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &ContactInput { company: Some("Rao Foods".into()), ..asha() }).unwrap();
    deal_for(&mut crm, &c.id);
    let d = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello", false).unwrap();
    let file = dir.path().join("mine.swytchflow");
    assert!(crm.back_up(&file, "too short").is_err() && !file.exists());
    crm.back_up(&file, PASS).unwrap();
    assert!(crm.back_up(&file, PASS).is_err(), "never over another file");
    let (saved, history) = (std::fs::read(&file).unwrap(), crm.history(99).unwrap());
    assert!(!saved.windows(4).any(|w| w == b"Asha") && !dir.path().join("mine.part").exists());
    elsewhere(|dir| {
        assert!(super::file::with_key(&file, &crate::vault::database_key().unwrap()).unwrap().is_none());
        Crm::restore(dir, &saved, PASS).unwrap();
        let mut crm = Crm::open(dir).unwrap();
        assert_eq!((crm.contact(&c.id).unwrap(), crm.history(99).unwrap()), (c.clone(), history));
        assert_eq!((crm.search("rao", 9).unwrap().len(), crm.home().unwrap().summary.open_deals), (2, 1));
        assert!(crm.approve_and_send(&d.id, &d.hash, |_| panic!("it may have been sent since the backup")).is_err());
        assert_eq!(crm.draft(&d.id).unwrap().state, DraftState::Unknown);
        crm.undo(crm.history(1).unwrap()[0].seq).unwrap();
    });
}

#[test]
fn a_bad_backup_changes_nothing_and_a_good_one_keeps_what_was_there() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let file = dir.path().join("mine.swytchflow");
    crm.back_up(&file, PASS).unwrap();
    let good = std::fs::read(&file).unwrap();
    let later = person(&mut crm, "Added later");
    drop(crm);
    let with = |sql: &str| {
        let odd = dir.path().join("odd.db");
        std::fs::write(&odd, &good).unwrap();
        super::file::with_key(&odd, PASS).unwrap().unwrap().execute_batch(sql).unwrap();
        std::fs::read(&odd).unwrap()
    };
    let mut flipped = good.clone();
    let middle = flipped.len() / 2;
    flipped[middle] ^= 1;
    let bad: [(&str, Vec<u8>, &str); 8] = [
        ("another passphrase", good.clone(), "nine purple kite"),
        ("one changed bit", flipped, PASS),
        ("cut off", good[..good.len() - 5000].to_vec(), PASS),
        ("empty", vec![], PASS),
        ("another kind of file", b"PK\x03\x04 this is a zip file".repeat(400), PASS),
        ("a newer version", with("PRAGMA user_version = 999"), PASS),
        ("a trigger of its own", with("CREATE TRIGGER t AFTER INSERT ON notes BEGIN DELETE FROM contacts; END"), PASS),
        ("a deal without a contact", with("PRAGMA foreign_keys = OFF; INSERT INTO notes VALUES ('n', 'x', 'nobody', NULL, '')"), PASS),
    ];
    for (why, bytes, pass) in &bad {
        assert!(Crm::restore(dir.path(), bytes, pass).is_err(), "{why}");
        assert_eq!(Crm::open(dir.path()).unwrap().contact(&later.id).unwrap(), later, "{why}");
        assert!(!dir.path().join("crm.db.restore").exists() && !dir.path().join("crm.db.new").exists(), "{why}");
    }
    Crm::restore(dir.path(), &good, PASS).unwrap();
    let crm = Crm::open(dir.path()).unwrap();
    assert!(crm.contact(&c.id).is_ok() && crm.contact(&later.id).is_err());
    drop(crm);
    std::fs::copy(dir.path().join(BEFORE), dir.path().join(FILE)).unwrap();
    assert!(Crm::open(dir.path()).unwrap().contact(&later.id).is_ok(), "the data before the restore still opens");
}

#[test]
fn an_upgrade_keeps_a_copy_and_a_broken_one_changes_nothing() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let now = super::schema::STEPS;
    let next = [now, &["ALTER TABLE notes ADD COLUMN pinned INTEGER"]].concat();
    let broken = [now, &["ALTER TABLE notes ADD COLUMN pinned INTEGER", "ALTER TABLE nothing ADD COLUMN x"]].concat();
    let had = super::file::version(crm.db()).unwrap();
    assert!(super::file::upgrade(&mut crm.open.db, Some(dir.path()), &broken).is_err());
    assert_eq!(super::file::version(crm.db()).unwrap(), had);
    assert!(crm.db().prepare("SELECT pinned FROM notes").is_err());
    super::file::upgrade(&mut crm.open.db, Some(dir.path()), &next).unwrap();
    crm.db().prepare("SELECT pinned FROM notes").unwrap();
    drop(crm);
    assert!(Crm::open(dir.path()).is_err(), "an older app leaves newer data alone");
    std::fs::copy(dir.path().join(format!("crm-before-version-{}.db", had + 1)), dir.path().join(FILE)).unwrap();
    assert_eq!(Crm::open(dir.path()).unwrap().contact(&c.id).unwrap(), c);
}

// ---------- timeline

#[test]
fn the_timeline_is_in_order_across_time_zones_and_pages() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let d = deal_for(&mut crm, &c.id);
    let other = person(&mut crm, "Ben");
    let log = |crm: &mut Crm, kind, title: &str, at: &str, deal: Option<&str>| {
        crm.add_activity(By::Person, &ActivityInput { kind, contact_id: c.id.clone(), deal_id: deal.map(Into::into), title: title.into(), text: String::new(), at: at.into(), minutes: Some(15) })
    };
    // The clocks on the walls say 15:00, 05:30 and 08:30. In truth they are an hour apart.
    log(&mut crm, ActivityKind::Call, "from Kolkata", "2026-12-01T15:00:00+05:30", Some(&d.id)).unwrap();
    log(&mut crm, ActivityKind::Meeting, "in New York", "2026-12-01T05:30:00-05:00", None).unwrap();
    log(&mut crm, ActivityKind::Call, "from London", "2026-12-01T08:30:00+00:00", None).unwrap();
    crm.add_note(By::Person, &c.id, Some(&d.id), "She liked it").unwrap();
    crm.draft_email(By::Agent, &c.id, Some(&d.id), "Proposal", "Hello", false).unwrap();
    crm.add_task(By::Person, &TaskInput { title: "Call back".into(), deal_id: Some(d.id.clone()), ..Default::default() }).unwrap();
    crm.update_deal(By::Agent, &d.id, &DealInput { stage: Some("Proposal sent".into()), title: Some("New site".into()), ..Default::default() }).unwrap();
    crm.update_deal(By::Agent, &d.id, &DealInput { amount: Some("5".into()), ..Default::default() }).unwrap();
    // Give what was just made a time of its own.
    for (table, col, at) in [("notes", "created", "2026-12-02"), ("drafts", "updated", "2026-12-03"), ("tasks", "created", "2026-12-04"), ("events", "at", "2026-12-05")] {
        crm.db().execute(&format!("UPDATE {table} SET {col} = '{at}T00:00:00Z'"), []).unwrap();
    }
    let want = ["Moved New site to Proposal sent", "Call back", "Proposal", "", "in New York", "from Kolkata", "from London"];
    let all = crm.contact_timeline(&c.id, None, 50).unwrap();
    assert_eq!(all.rows.iter().map(|m| m.title.as_str()).collect::<Vec<_>>(), want);
    assert_eq!((all.rows[5].at.as_str(), all.rows[3].detail.as_str(), all.rows[2].detail.as_str()), ("2026-12-01T09:30:00Z", "She liked it", "expired"));
    for limit in 1..4 {
        let (mut got, mut after) = (vec![], None);
        loop {
            let p = crm.contact_timeline(&c.id, after.as_deref(), limit).unwrap();
            got.extend(p.rows);
            after = p.next;
            if after.is_none() { break; }
        }
        assert_eq!(got, all.rows, "{limit} at a time");
    }
    assert_eq!(crm.deal_timeline(&d.id, None, 50).unwrap().rows.len(), 5, "without the two calls about nothing");
    assert!(crm.contact_timeline(&other.id, None, 50).unwrap().rows.is_empty());
    for (title, at) in [("", "2026-12-01T15:00:00+05:30"), ("x", "2026-12-01T15:00:00"), ("x", "2026-02-30T15:00:00+05:30")] {
        assert!(log(&mut crm, ActivityKind::Call, title, at, None).is_err(), "{title:?} {at}");
    }
    crm.delete_contact(&c.id).unwrap();
    assert!(crm.contact_timeline(&c.id, None, 50).unwrap().rows.is_empty());
}

// ---------- people and companies

#[test]
fn marketing_waits_for_recorded_consent() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &ContactInput { legal: Some(Legal::Individual), ..asha() }).unwrap();
    assert_eq!(crm.contact(&c.id).unwrap().legal, Legal::Individual);
    let consent = |state, source: &str, day: &str| ContactInput { consent: Some(Consent { state, source: source.into(), day: day.into() }), ..Default::default() };
    assert!(crm.draft_email(By::Agent, &c.id, None, "Offer", "20% off", true).is_err());
    crm.draft_email(By::Agent, &c.id, None, "Your question", "Here is the answer", false).unwrap();
    let yes = consent(ConsentState::Given, "Form on the website", "2026-12-01");
    for bad in [consent(ConsentState::Given, "", "2026-12-01"), consent(ConsentState::Given, "Form", ""), consent(ConsentState::Given, "Form", "yesterday")] {
        assert!(crm.update_contact(By::Person, &c.id, &bad).is_err());
    }
    assert!(crm.update_contact(By::Agent, &c.id, &yes).is_err() && crm.add_contact(By::Agent, &ContactInput { name: Some("New".into()), ..yes.clone() }).is_err());
    crm.update_contact(By::Person, &c.id, &yes).unwrap();
    let d = crm.draft_email(By::Agent, &c.id, None, "Offer", "20% off", true).unwrap();
    // They change their mind before it is approved. The assistant may write that down, and not take it back.
    crm.update_contact(By::Agent, &c.id, &consent(ConsentState::Refused, "Said so on the phone", "2026-12-20")).unwrap();
    assert!(crm.approve_and_send(&d.id, &d.hash, |_| panic!("this must not be sent")).is_err());
    assert!(crm.update_contact(By::Agent, &c.id, &consent(ConsentState::Unknown, "", "")).is_err());
}

#[test]
fn a_contact_has_one_main_address_and_shares_none() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let list = |v: &[&str]| Some(v.iter().map(|t| (*t).to_string()).collect::<Vec<_>>());
    let c = crm.add_contact(By::Person, &ContactInput { more_emails: list(&["a@work.example", "ASHA@rao.example", "a@work.example"]), more_phones: list(&["+44 20 7946 0000"]), ..asha() }).unwrap();
    assert_eq!((c.email.as_str(), &c.more_emails[..], c.phone.as_str()), ("asha@rao.example", &["a@work.example".to_string()][..], "+44 20 7946 0000"), "each once, and a lone other one is the main one");
    let to = |email: &str| ContactInput { email: Some(email.into()), ..Default::default() };
    let swapped = crm.update_contact(By::Person, &c.id, &to("a@work.example")).unwrap();
    assert_eq!((swapped.email.as_str(), &swapped.more_emails[..]), ("a@work.example", &["asha@rao.example".to_string()][..]));
    assert_eq!(crm.search("asha@rao", 9).unwrap().len(), 1);
    // Nobody else can have either of them, as the main one or as another.
    let other = person(&mut crm, "Ben");
    assert!(crm.update_contact(By::Person, &other.id, &to("asha@rao.example")).is_err());
    assert!(crm.update_contact(By::Person, &other.id, &ContactInput { more_emails: list(&["a@work.example"]), ..Default::default() }).is_err());
    assert!(crm.update_contact(By::Agent, &c.id, &to("asha@rao.example")).is_err(), "the assistant can't choose where mail goes");
    assert!(crm.update_contact(By::Agent, &c.id, &ContactInput { more_emails: list(&[]), ..Default::default() }).is_err());
    // A freed address can be used, and then undo can't give it back.
    crm.update_contact(By::Person, &c.id, &ContactInput { more_emails: list(&[]), ..Default::default() }).unwrap();
    let seq = crm.history(1).unwrap()[0].seq;
    crm.update_contact(By::Person, &other.id, &to("asha@rao.example")).unwrap();
    assert!(format!("{:#}", crm.undo(seq).unwrap_err()).contains("Another contact has that email address now."));
}

#[test]
fn a_company_keeps_its_details() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &ContactInput { company: Some("Rao Foods".into()), ..asha() }).unwrap();
    crm.add_contact(By::Person, &ContactInput { name: Some("Ben".into()), company: Some("Reed".into()), ..Default::default() }).unwrap();
    let id = c.company_id.unwrap();
    let k = crm.update_company(&id, &CompanyInput { domain: Some("https://www.Rao.example/about".into()), address: Some("1 High St\nLondon".into()), country: Some("gb".into()), tax_id: Some("GB123456789".into()), phone: Some("020 7946 0000".into()), ..Default::default() }).unwrap();
    assert_eq!((k.domain.as_str(), k.country.as_str(), crm.company(&id).unwrap() == k), ("rao.example", "GB", true));
    for bad in [CompanyInput { name: Some("reed".into()), ..Default::default() }, CompanyInput { name: Some(" ".into()), ..Default::default() }, CompanyInput { country: Some("U1".into()), ..Default::default() }, CompanyInput { domain: Some("rao".into()), ..Default::default() }, CompanyInput { domain: Some("127.0.0.1".into()), ..Default::default() }] {
        assert!(crm.update_company(&id, &bad).is_err(), "{bad:?}");
    }
    crm.update_company(&id, &CompanyInput { name: Some("Rao & Co".into()), ..Default::default() }).unwrap();
    assert_eq!(crm.search("rao co", 9).unwrap().len(), 1);
}

// ---------- custom fields

fn field(crm: &mut Crm, on: &str, name: &str, kind: FieldKind, options: &[&str]) -> Field {
    crm.add_field(on, kind, &FieldInput { name: Some(name.into()), options: Some(options.iter().map(|o| (*o).to_string()).collect()), ..Default::default() }).unwrap()
}

fn with(f: &Field, v: &str) -> ContactInput {
    ContactInput { fields: Some(Values::from([(f.id.clone(), v.into())])), ..Default::default() }
}

#[test]
fn each_kind_of_field_takes_only_its_own_values() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = person(&mut crm, "Asha");
    let kinds = [
        (field(&mut crm, "contact", "Nickname", FieldKind::Text, &[]), vec![(" Ash ", "Ash")], vec!["a\u{202E}b"]),
        (field(&mut crm, "contact", "Seats", FieldKind::Number, &[]), vec![("1,250.50", "1250.5"), ("-0", "0"), ("007", "7")], vec!["many", "1e5", "1.2.3", "1234567890123456", "."]),
        (field(&mut crm, "contact", "Birthday", FieldKind::Date, &[]), vec![("2028-02-29", "2028-02-29")], vec!["2027-02-29", "29/02/2028"]),
        (field(&mut crm, "contact", "Size", FieldKind::Choice, &["Small", "Large"]), vec![("large", "Large")], vec!["Medium"]),
        (field(&mut crm, "contact", "VIP", FieldKind::YesNo, &[]), vec![("Yes", "yes"), ("false", "no")], vec!["maybe"]),
        (field(&mut crm, "contact", "Site", FieldKind::Link, &[]), vec![("https://rao.example/a", "https://rao.example/a")], vec!["http://rao.example", "javascript:alert(1)", "https://user:pw@rao.example", "rao.example"]),
    ];
    for (f, good, bad) in &kinds {
        for (typed, kept) in good {
            assert_eq!(crm.update_contact(By::Person, &c.id, &with(f, typed)).unwrap().fields[&f.id], *kept, "{} {typed}", f.name);
        }
        for typed in bad {
            assert!(crm.update_contact(By::Person, &c.id, &with(f, typed)).is_err(), "{} {typed}", f.name);
        }
    }
    let f = &kinds[0].0;
    assert!(!crm.update_contact(By::Person, &c.id, &with(f, "")).unwrap().fields.contains_key(&f.id), "empty clears it");
    // An option that is taken off the list stays where it is used, and can't be chosen again.
    let size = &kinds[3].0;
    crm.update_field(&size.id, &FieldInput { options: Some(vec!["Small".into()]), ..Default::default() }).unwrap();
    crm.update_contact(By::Person, &c.id, &with(size, "Large")).unwrap();
    crm.update_contact(By::Person, &c.id, &with(size, "Small")).unwrap();
    assert!(crm.update_contact(By::Person, &c.id, &with(size, "Large")).is_err());
}

#[test]
fn a_date_field_on_deals_sorts_searches_and_undoes_like_a_built_in_one() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = person(&mut crm, "Asha");
    let f = field(&mut crm, "deal", "Handover", FieldKind::Date, &[]);
    let days = ["2027-03-01", "", "2026-12-31", "2027-01-15"];
    let ids: Vec<String> = days.iter().map(|day| crm.add_deal(By::Person, &DealInput { title: Some(format!("Job {day}")), contact_id: Some(c.id.clone()), fields: Some(Values::from([("handover".into(), (*day).into())])), ..Default::default() }).unwrap().id).collect();
    let sorted = |crm: &Crm, descending| crm.deals(&ListQuery { sort: f.id.clone(), descending, ..Default::default() }).unwrap().rows.iter().map(|r| ids.iter().position(|i| *i == r.deal.id).unwrap()).collect::<Vec<_>>();
    assert_eq!((sorted(&crm, false), sorted(&crm, true)), (vec![2, 3, 0, 1], vec![0, 3, 2, 1]), "a deal without a day is last both ways");
    assert_eq!(crm.search("2027-03-01", 9).unwrap()[0].id, ids[0]);
    crm.update_deal(By::Person, &ids[0], &DealInput { fields: Some(Values::from([(f.id.clone(), "2026-01-01".into())])), ..Default::default() }).unwrap();
    assert_eq!(sorted(&crm, false)[0], 0);
    let seq = crm.history(1).unwrap()[0].seq;
    crm.undo(seq).unwrap();
    assert_eq!(sorted(&crm, false), [2, 3, 0, 1]);
}

#[test]
fn renaming_or_removing_a_field_loses_no_value() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = person(&mut crm, "Asha");
    let f = field(&mut crm, "contact", "Size", FieldKind::Number, &[]);
    crm.update_contact(By::Person, &c.id, &with(&f, "7")).unwrap();
    crm.update_field(&f.id, &FieldInput { name: Some("Team size".into()), ..Default::default() }).unwrap();
    crm.update_field(&f.id, &FieldInput { removed: Some(true), ..Default::default() }).unwrap();
    assert_eq!(crm.contact(&c.id).unwrap().fields[&f.id], "7");
    assert!(crm.update_contact(By::Person, &c.id, &with(&f, "8")).is_err(), "a removed field can't be filled in");
    let again = field(&mut crm, "contact", "team SIZE", FieldKind::Text, &[]);
    assert!(crm.update_field(&f.id, &FieldInput { removed: Some(false), ..Default::default() }).is_err(), "two fields with one name");
    crm.update_field(&again.id, &FieldInput { removed: Some(true), ..Default::default() }).unwrap();
    crm.update_field(&f.id, &FieldInput { removed: Some(false), ..Default::default() }).unwrap();
    assert_eq!(crm.update_contact(By::Person, &c.id, &with(&f, "8")).unwrap().fields[&f.id], "8");
    for (on, kind, name, options) in [("task", FieldKind::Text, "x", 0), ("deal", FieldKind::Text, "", 0), ("deal", FieldKind::Choice, "x", 0), ("deal", FieldKind::Text, "x", 1), ("deal", FieldKind::Choice, "x", 101)] {
        let i = FieldInput { name: Some(name.into()), options: Some((0..options).map(|i| format!("o{i}")).collect()), ..Default::default() };
        assert!(crm.add_field(on, kind, &i).is_err(), "{on} {kind:?} {name:?} {options}");
    }
    for i in 0..59 {
        field(&mut crm, "contact", &format!("f{i}"), FieldKind::Text, &[]);
    }
    assert!(crm.add_field("contact", FieldKind::Text, &FieldInput { name: Some("one more".into()), ..Default::default() }).is_err(), "60 at most");
}

// ---------- speed

thread_local!(static ASKED: RefCell<Vec<String>> = const { RefCell::new(vec![]) });

/// The SQL a screen sends, with its values filled in. What triggers and searches do inside one
/// statement is not counted.
fn asked<R>(crm: &mut Crm, screen: impl FnOnce(&Crm) -> R) -> (R, Vec<String>) {
    use rusqlite::trace::{TraceEvent, TraceEventCodes};
    ASKED.take();
    crm.open.db.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(|e: TraceEvent<'_>| {
        if let TraceEvent::Stmt(s, text) = e {
            if !text.starts_with("--") {
                ASKED.with_borrow_mut(|a| a.push(s.expanded_sql().unwrap_or_else(|| text.into())));
            }
        }
    })).unwrap();
    let r = screen(crm);
    crm.open.db.trace_v2(TraceEventCodes::empty(), None::<fn(TraceEvent)>).unwrap();
    (r, ASKED.take().into_iter().filter(|q| q.starts_with("SELECT") || q.starts_with("WITH")).collect())
}

type Screen = (&'static str, Box<dyn Fn(&Crm)>);

/// Every read a window or the assistant does. A new screen belongs in this list.
fn screens(contact: &str, field: &str) -> Vec<Screen> {
    let (contact, field) = (contact.to_owned(), field.to_owned());
    let same = contact.clone();
    vec![
        ("home", Box::new(|c| drop(c.home().unwrap()))),
        ("contacts", Box::new(|c| drop(c.contacts(&ListQuery::default()).unwrap()))),
        ("contacts, a middle page", Box::new(|c| {
            let after = c.contacts(&ListQuery { limit: 5, ..Default::default() }).unwrap().next;
            ASKED.take();
            drop(c.contacts(&ListQuery { after, ..Default::default() }).unwrap())
        })),
        ("contacts, searched", Box::new(|c| drop(c.contacts(&ListQuery { search: "person 1".into(), ..Default::default() }).unwrap()))),
        ("deals", Box::new(|c| drop(c.deals(&ListQuery::default()).unwrap()))),
        ("deals by amount", Box::new(|c| drop(c.deals(&ListQuery { sort: "amount".into(), ..Default::default() }).unwrap()))),
        ("deals by a custom field", Box::new(move |c| drop(c.deals(&ListQuery { sort: field.clone(), limit: 5, ..Default::default() }).unwrap()))),
        ("board", Box::new(|c| drop(c.board("main", 20).unwrap()))),
        ("contact", Box::new(move |c| drop(c.contact_card(&contact).unwrap()))),
        ("timeline", Box::new(move |c| drop(c.contact_timeline(&same, None, 30).unwrap()))),
        ("search", Box::new(|c| drop(c.search("person 1", 20).unwrap()))),
        ("past drafts", Box::new(|c| drop(c.past_drafts(30).unwrap()))),
        ("history", Box::new(|c| drop(c.history(50).unwrap()))),
    ]
}

fn grow(crm: &mut Crm, from: usize, to: usize) {
    // One transaction, so a thousand records take seconds and not minutes.
    crm.open.db.execute_batch("PRAGMA synchronous = OFF").unwrap();
    for i in from..to {
        let c = crm.add_contact(By::Person, &ContactInput { name: Some(format!("Person {i}")), email: Some(format!("p{i}@x.example")), company: Some(format!("Company {}", i / 5)), ..Default::default() }).unwrap();
        let d = crm.add_deal(By::Person, &DealInput { title: Some(format!("Deal {i}")), contact_id: Some(c.id.clone()), amount: Some(i.to_string()), fields: Some(Values::from([("Service".into(), format!("S{i}"))])), ..Default::default() }).unwrap();
        crm.add_task(By::Person, &TaskInput { title: format!("Call {i}"), deal_id: Some(d.id), ..Default::default() }).unwrap();
        crm.add_note(By::Person, &c.id, None, "Hello").unwrap();
        if i < 100 {
            crm.draft_email(By::Person, &c.id, None, "Hi", "Hello", false).unwrap();
        }
    }
}

#[test]
fn a_screen_asks_the_same_number_of_questions_for_any_amount_of_data() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    grow(&mut crm, 0, 10);
    let first = crm.contacts(&ListQuery::default()).unwrap().rows[0].contact.id.clone();
    let screens = screens(&first, "service");
    let count = |crm: &mut Crm| screens.iter().map(|(name, s)| (*name, asked(crm, s).1.len())).collect::<Vec<_>>();
    let few = count(&mut crm);
    grow(&mut crm, 10, 1000);
    assert_eq!(few, count(&mut crm), "a query per row (N+1)");
    for (name, n) in few {
        assert!((1..=8).contains(&n), "{name} asks {n} questions");
    }
    // The plan of each question, on the big database: no walk through a whole table that grows.
    let growing = ["contacts", "companies", "deals", "tasks", "notes", "drafts", "events", "changes", "field_values", " r", " c", " d", " t", " k", " x", " v"];
    for (name, s) in &screens {
        for sql in asked(&mut crm, s).1 {
            let mut q = crm.open.db.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
            let plan: Vec<String> = q.query_map([], |r| r.get(3)).unwrap().map(Result::unwrap).collect();
            for step in &plan {
                let what = step.strip_prefix("SCAN ").unwrap_or("");
                let table = what.split(' ').next().unwrap_or("");
                let ordered = sql.contains("LIMIT") && what.contains("USING") && what.contains("INDEX") || (table == "e" && sql.contains("LIMIT"));
                let small = ["business", "pipelines", "stages", "fields"].iter().any(|t| sql.contains(&format!("FROM {t} r")));
                let counted = sql.starts_with("SELECT (SELECT count(*) FROM contacts)");
                assert!(!growing.iter().any(|g| g.trim() == table) || ordered || small || counted, "{name}: {step}\n{sql}\n{plan:#?}");
            }
        }
    }
}

// ---------- the move from the first form of the file

/// What the version before this one wrote.
fn old_file(dir: &std::path::Path) {
    use serde_json::json;
    let db = rusqlite::Connection::open(dir.join(FILE)).unwrap();
    db.execute_batch("CREATE TABLE records (kind TEXT NOT NULL, id TEXT NOT NULL, data BLOB NOT NULL, PRIMARY KEY (kind, id)) WITHOUT ROWID; CREATE TABLE events (seq INTEGER PRIMARY KEY AUTOINCREMENT, data BLOB NOT NULL); PRAGMA user_version = 1;").unwrap();
    let seal = |kind: &str, id: &str, v: &serde_json::Value| crate::vault::lock_for(&format!("crm:{kind}:{id}"), &serde_json::to_vec(v).unwrap()).unwrap();
    let t = "2026-12-27T10:00:00Z";
    let contact = json!({"id": "c1", "name": "Asha Rao", "email": "asha@rao.example", "phone": "", "company_id": "k1", "source": "Referral", "tags": ["vip"], "do_not_contact": true, "created": t, "updated": t});
    let deal = |stage: &str| json!({"id": "d1", "title": "Website", "contact_id": "c1", "stage": stage, "amount": 5000, "currency": "INR", "fields": {"Service": "Design", "Batch": "May"}, "created": t, "updated": t, "stage_since": t});
    let business = json!({"name": "Mehta Studio", "template": "agency", "currency": "INR", "fields": ["Service", "Start date"], "stages": [{"id": "enquiry", "name": "Enquiry", "outcome": "open"}, {"id": "signed", "name": "Signed", "outcome": "won"}, {"id": "lost", "name": "Lost", "outcome": "lost"}]});
    for (kind, id, v) in [
        ("business", "main", business.clone()),
        ("company", "k1", json!({"id": "k1", "name": "Rao Foods", "created": t})),
        ("contact", "c1", contact),
        ("deal", "d1", deal("signed")),
        ("task", "t1", json!({"id": "t1", "title": "Call", "due": "", "done": false, "contact_id": "c1", "deal_id": null, "created": t})),
        ("note", "n1", json!({"id": "n1", "text": "Likes blue", "contact_id": "c1", "deal_id": "d1", "created": t})),
        ("draft", "x1", json!({"id": "x1", "contact_id": "c1", "deal_id": null, "action": {"kind": "email", "to": "asha@rao.example", "subject": "Hi", "body": "Hello"}, "by": "agent", "state": "waiting", "hash": "h", "note": "", "created": t, "updated": t})),
    ] {
        db.execute("INSERT INTO records VALUES (?1, ?2, ?3)", (kind, id, seal(kind, id, &v))).unwrap();
    }
    for (seq, what, changes) in [
        (1, "Set up Mehta Studio", json!([{"kind": "business", "id": "main", "before": null, "after": business}])),
        (2, "Moved Website to Signed", json!([{"kind": "deal", "id": "d1", "before": deal("enquiry"), "after": deal("signed")}])),
    ] {
        db.execute("INSERT INTO events VALUES (?1, ?2)", (seq, seal("event", &seq.to_string(), &json!({"seq": 0, "at": t, "by": "person", "what": what, "changes": changes, "undoes": null})))).unwrap();
    }
}

#[test]
fn an_old_file_moves_over_with_nothing_lost() {
    let _key = test_key();
    let dir = tempfile::tempdir().unwrap();
    old_file(dir.path());
    let before = std::fs::read(dir.path().join(FILE)).unwrap();
    let mut crm = Crm::open(dir.path()).unwrap();
    let card = crm.contact_card("c1").unwrap();
    assert!(card.contact.do_not_contact && card.contact.tags == ["vip"] && card.company.unwrap().name == "Rao Foods");
    assert_eq!((card.notes[0].text.as_str(), card.tasks[0].title.as_str(), card.drafts[0].hash.as_str()), ("Likes blue", "Call", "h"));
    let b = crm.business().unwrap().unwrap();
    let field = |name: &str| b.fields.iter().find(|f| f.name == name).unwrap();
    assert_eq!((card.deals[0].fields[&field("Service").id].as_str(), card.deals[0].fields[&field("Batch").id].as_str()), ("Design", "May"));
    assert_eq!((field("Service").removed, field("Batch").removed), (false, true));
    // The history still works: this undoes a change the old version made.
    crm.undo(2).unwrap();
    assert_eq!(crm.deal("d1").unwrap().stage, "enquiry");
    assert!(crm.undo(1).unwrap_err().to_string().contains("older version"));
    assert_eq!(std::fs::read(dir.path().join(old::BACKUP)).unwrap(), before, "the old file is kept as it was");
    assert!(!dir.path().join("crm.db.new").exists());
}

#[test]
fn a_move_that_stops_halfway_starts_again() {
    let _key = test_key();
    let dir = tempfile::tempdir().unwrap();
    old_file(dir.path());
    let before = std::fs::read(dir.path().join(FILE)).unwrap();
    // The power went while the new file was being written.
    std::fs::write(dir.path().join("crm.db.new"), b"half a file").unwrap();
    std::fs::write(dir.path().join("crm.db.new-journal"), b"half a journal").unwrap();
    assert_eq!(Crm::open(dir.path()).unwrap().contact("c1").unwrap().name, "Asha Rao");
    // A row that can't be read stops the move, and the old file stays as it was.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(FILE), &before).unwrap();
    rusqlite::Connection::open(dir.path().join(FILE)).unwrap().execute("UPDATE records SET data = x'00' WHERE id = 'n1'", []).unwrap();
    let damaged = std::fs::read(dir.path().join(FILE)).unwrap();
    for _ in 0..2 {
        let e = Crm::open(dir.path()).err().unwrap().to_string();
        assert!(e.contains("note can't be opened"), "{e}");
        assert_eq!(std::fs::read(dir.path().join(FILE)).unwrap(), damaged);
    }
}

#[test]
fn four_windows_that_start_together_move_it_once() {
    let _key = test_key();
    let dir = tempfile::tempdir().unwrap();
    old_file(dir.path());
    std::thread::scope(|s| {
        for i in 0..4 {
            let dir = dir.path();
            s.spawn(move || person(&mut Crm::open(dir).unwrap(), &format!("New {i}")));
        }
    });
    assert_eq!(walk(&Crm::open(dir.path()).unwrap(), &ListQuery::default()).len(), 5);
}
