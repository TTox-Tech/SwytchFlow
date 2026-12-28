//! The CRM itself: contacts, companies, deals, tasks, notes and their history.
//!
//! * Everything lives in one SQLite file on this computer (`store`). Each row is encrypted and
//!   bound to its own place, so a row can't be read, changed or moved outside the app.
//! * Every change is one transaction with one history entry that holds the record before and
//!   after. That is what makes a change by the assistant safe to undo.
//! * Nothing here talks to the internet. What leaves the computer is a draft (`outbox`), and a
//!   draft is sent only after a person approves exactly what they saw.

mod business;
mod outbox;
mod records;
mod store;
#[cfg(test)]
mod tests;

pub use business::{templates, Business, Outcome, Stage, Template};
pub use outbox::{Action, Draft, DraftState, Sent};
pub use records::{Company, Contact, ContactInput, Deal, DealInput, Note, Task, TaskInput};
pub use store::{Change, Crm, Event, Hit, Summary, FILE};

use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

/// Who made a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    Person,
    Agent,
}

/// Currencies a deal can be in. All three have two decimals, so amounts are kept in the smallest
/// unit (paise, cents, pence) and never as a fraction.
pub const CURRENCIES: [&str; 3] = ["INR", "USD", "GBP"];

/// Characters that hide or reorder text. Joiners stay: Hindi and other Indic names need them.
fn hides(c: char) -> bool {
    crate::hidden_char(c) && !matches!(c, '\u{200C}' | '\u{200D}')
}

/// One line of text a person will read: trimmed, not too long, nothing hidden in it.
pub(crate) fn line(what: &str, text: &str, max: usize) -> Result<String> {
    let text = text.trim();
    ensure!(text.chars().count() <= max, "{what} is too long (at most {max} characters).");
    ensure!(!text.chars().any(hides), "{what} contains hidden characters.");
    Ok(text.to_owned())
}

/// The same for text with several lines.
pub(crate) fn prose(what: &str, text: &str, max: usize) -> Result<String> {
    let text = text.trim().replace("\r\n", "\n");
    ensure!(text.chars().count() <= max, "{what} is too long (at most {max} characters).");
    ensure!(!text.chars().any(|c| hides(c) && c != '\n' && c != '\t'), "{what} contains hidden characters.");
    Ok(text)
}

/// A calendar day, `YYYY-MM-DD`, that exists.
pub(crate) fn day(text: &str) -> Result<String> {
    let t = text.trim();
    let part = |from: usize, to: usize| t.get(from..to).filter(|p| p.bytes().all(|b| b.is_ascii_digit())).and_then(|p| p.parse::<u32>().ok());
    let ok = t.len() == 10 && t.as_bytes()[4] == b'-' && t.as_bytes()[7] == b'-';
    let good = ok.then(|| Some((part(0, 4)?, part(5, 7)?, part(8, 10)?))).flatten().is_some_and(|(y, m, d)| {
        let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
        let last = match m { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 if leap => 29, 2 => 28, _ => 0 };
        (2000..=2100).contains(&y) && (1..=last).contains(&d)
    });
    ensure!(good, "Write the date as YYYY-MM-DD.");
    Ok(t.to_owned())
}

/// `a***@example.com`: enough to recognise an address, not enough to use it.
pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((name, host)) => format!("{}***@{host}", name.chars().next().unwrap_or('*')),
        None => String::new(),
    }
}

/// The last two digits of a phone number.
pub fn mask_phone(phone: &str) -> String {
    let digits: Vec<char> = phone.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 4 { String::new() } else { format!("***{}", digits[digits.len() - 2..].iter().collect::<String>()) }
}
