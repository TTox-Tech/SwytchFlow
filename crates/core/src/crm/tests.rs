use super::*;
use crate::vault::test_key;

fn open() -> (tempfile::TempDir, Crm) {
    let dir = tempfile::tempdir().unwrap();
    let mut crm = Crm::open(dir.path()).unwrap();
    crm.set_business(Business::from_template("Mehta Studio", "agency", "INR").unwrap()).unwrap();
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
    for t in templates() {
        let b = Business::from_template("Shop", t.id, "GBP").unwrap();
        let ids: std::collections::HashSet<_> = b.stages.iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), b.stages.len(), "{}: stage ids repeat", t.id);
        assert_eq!(b.stages[0].outcome, Outcome::Open);
        for o in [Outcome::Won, Outcome::Lost] {
            assert_eq!(b.stages.iter().filter(|s| s.outcome == o).count(), 1);
        }
    }
    assert!(Business::from_template("Shop", "agency", "EUR").is_err());
    assert!(Business::from_template(" ", "agency", "INR").is_err());
}

#[test]
fn amounts_days_and_addresses_are_checked() {
    use super::records::{amount, email};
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
    assert_eq!(crm.companies().unwrap()[0].name, "Rao Foods");
    let raw = std::fs::read(dir.path().join(FILE)).unwrap();
    for secret in [&b"Asha"[..], b"rao.example", b"Website", b"Rao Foods", b"Mehta"] {
        assert!(!raw.windows(secret.len()).any(|w| w == secret), "{} is readable in the file", String::from_utf8_lossy(secret));
    }
    #[cfg(unix)]
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(dir.path().join(FILE)).unwrap().permissions()) & 0o777, 0o600);
}

#[test]
fn a_row_put_in_another_place_is_refused() {
    let _key = test_key();
    let (dir, mut crm) = open();
    let a = crm.add_contact(By::Person, &asha()).unwrap();
    let b = crm.add_contact(By::Person, &ContactInput { name: Some("Ben".into()), ..Default::default() }).unwrap();
    let db = rusqlite::Connection::open(dir.path().join(FILE)).unwrap();
    db.execute("UPDATE records SET data = (SELECT data FROM records WHERE id = ?1) WHERE id = ?2", [&a.id, &b.id]).unwrap();
    let e = crm.contact(&b.id).unwrap_err().to_string();
    assert!(e.contains("can't be opened"), "{e}");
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
    let shop = Business::from_template("Mehta Stores", "shop", "INR").unwrap();
    crm.set_business(shop.clone()).unwrap();
    assert_eq!(crm.deal(&open.id).unwrap().stage, "enquiry");
    assert_eq!(shop.outcome(&crm.deal(&won.id).unwrap().stage), Outcome::Won);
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
    crm.draft_email(By::Agent, &c.id, Some(&d.id), "Hi", "Hello").unwrap();
    crm.delete_deal(&d.id).unwrap();
    assert_eq!((crm.tasks().unwrap()[0].deal_id.clone(), crm.notes(&c.id).unwrap()[0].deal_id.clone(), crm.drafts().unwrap()[0].deal_id.clone()), (None, None, None));
    crm.undo(crm.history(1).unwrap()[0].seq).unwrap();
    crm.delete_contact(&c.id).unwrap();
    assert!(crm.contacts().unwrap().is_empty() && crm.deals().unwrap().is_empty() && crm.tasks().unwrap().is_empty() && crm.drafts().unwrap().is_empty() && crm.notes(&c.id).unwrap().is_empty());
    crm.undo(crm.history(1).unwrap()[0].seq).unwrap();
    assert_eq!((crm.contact(&c.id).unwrap(), crm.deal(&d.id).unwrap()), (c.clone(), d));
    assert_eq!((crm.notes(&c.id).unwrap().len(), crm.drafts().unwrap().len()), (1, 1));
}

#[test]
fn the_agent_cannot_lift_do_not_contact_or_swap_an_address() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &ContactInput { do_not_contact: Some(true), ..asha() }).unwrap();
    let set = |i| ContactInput { do_not_contact: Some(i), ..Default::default() };
    assert!(crm.update_contact(By::Agent, &c.id, &set(false)).is_err());
    assert!(crm.draft_email(By::Agent, &c.id, None, "Hi", "Hello").unwrap_err().to_string().contains("not to be contacted"));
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
    let d = crm.draft_email(By::Agent, &c.id, None, "Proposal", "Hello Asha").unwrap();
    let never = |_: &Draft| -> Sent { panic!("this must not be sent") };
    assert!(crm.approve_and_send(&d.id, "0000", never).is_err());
    let edited = crm.edit_draft(&d.id, &d.hash, &Action::Email { to: "thief@evil.example".into(), subject: "Proposal".into(), body: "Hello again".into() }).unwrap();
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
    let d = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello").unwrap();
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
    let d = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello").unwrap();
    // The app dies in the middle of the call.
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crm.approve_and_send(&d.id, &d.hash, |_| panic!("power cut"))));
    assert!(died.is_err());
    drop(crm);
    let mut crm = Crm::open(dir.path()).unwrap();
    assert_eq!(crm.drafts().unwrap()[0].state, DraftState::Sending);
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
fn a_changed_contact_or_a_leaked_key_stops_the_draft() {
    let _key = test_key();
    let (_dir, mut crm) = open();
    let c = crm.add_contact(By::Person, &asha()).unwrap();
    let never = |_: &Draft| -> Sent { panic!("this must not be sent") };
    let d = crm.draft_email(By::Agent, &c.id, None, "Hi", "Hello").unwrap();
    crm.update_contact(By::Person, &c.id, &ContactInput { email: Some("new@rao.example".into()), ..Default::default() }).unwrap();
    assert!(crm.approve_and_send(&d.id, &d.hash, never).is_err());
    let d = crm.edit_draft(&d.id, &d.hash, &d.action).unwrap();
    crm.update_contact(By::Person, &c.id, &ContactInput { do_not_contact: Some(true), ..Default::default() }).unwrap();
    assert!(crm.approve_and_send(&d.id, &d.hash, never).is_err());
    crm.update_contact(By::Person, &c.id, &ContactInput { do_not_contact: Some(false), ..Default::default() }).unwrap();
    for (subject, body) in [("", "x"), ("x", ""), ("a\nBcc: x@y.zz", "x"), ("x", "key AKIAIOSFODNN7EXAMPLE"), ("x", "pay\u{202E}now")] {
        assert!(crm.draft_email(By::Agent, &c.id, None, subject, body).is_err(), "{subject:?} {body:?}");
    }
    for starts in ["2026-12-30T15:00:00", "2026-12-30T15:00:00Z", "2026-02-30T15:00:00+05:30", "2026-12-30T25:00:00+05:30", "tomorrow"] {
        assert!(crm.draft_meeting(By::Agent, &c.id, None, "Demo", starts, 30).is_err(), "{starts}");
    }
    assert!(crm.draft_meeting(By::Agent, &c.id, None, "Demo", "2026-12-30T15:00:00+05:30", 0).is_err());
    crm.draft_meeting(By::Agent, &c.id, None, "Demo", "2026-12-30T15:00:00+05:30", 30).unwrap();
    let mine = crm.draft_email(By::Person, &c.id, None, "Hi", "Hello").unwrap();
    assert!(crm.reject_draft(By::Agent, &mine.id).is_err(), "the agent can take back only its own");
}
