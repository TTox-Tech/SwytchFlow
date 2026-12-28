//! What every part of the CRM shares: who did something, checked text, days, money and lists.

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
pub fn line(what: &str, text: &str, max: usize) -> Result<String> {
    let text = text.trim();
    ensure!(text.chars().count() <= max, "{what} is too long (at most {max} characters).");
    ensure!(!text.chars().any(hides), "{what} contains hidden characters.");
    Ok(text.to_owned())
}

/// The same for text with several lines.
pub fn prose(what: &str, text: &str, max: usize) -> Result<String> {
    let text = text.trim().replace("\r\n", "\n");
    ensure!(text.chars().count() <= max, "{what} is too long (at most {max} characters).");
    ensure!(!text.chars().any(|c| hides(c) && c != '\n' && c != '\t'), "{what} contains hidden characters.");
    Ok(text)
}

/// A calendar day, `YYYY-MM-DD`, that exists.
pub fn day(text: &str) -> Result<String> {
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

/// A time of day, `HH:MM`.
pub fn clock(text: &str) -> Result<String> {
    let t = text.trim();
    let part = |r: std::ops::Range<usize>| t.get(r).filter(|p| p.bytes().all(|b| b.is_ascii_digit())).and_then(|p| p.parse::<u32>().ok());
    ensure!(t.len() == 5 && t.as_bytes()[2] == b':' && part(0..2).is_some_and(|h| h < 24) && part(3..5).is_some_and(|m| m < 60), "Write the time as HH:MM.");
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

/// A name as it is compared and sorted: any case, single spaces.
pub fn fold(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The most rows one list answers with.
pub const MAX_PAGE: usize = 200;

/// How a rule compares. Not every one fits every kind of value; `filter` knows which.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Has,
    HasNot,
    Is,
    IsNot,
    Empty,
    Filled,
    More,
    Less,
    Before,
    After,
    /// More than so many days ago.
    Older,
    /// In the last so many days, today included.
    Within,
    /// In the next so many days, today included.
    Ahead,
}

/// One rule of a filter: a column or the id of a custom field, how to compare, and with what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub field: String,
    pub op: Op,
    #[serde(default)]
    pub value: String,
}

/// Records that fit every rule, or with `any` at least one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Filter {
    pub any: bool,
    pub rules: Vec<Rule>,
}

/// Which part of a list to show.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ListQuery {
    /// Only records that contain every word of this.
    pub search: String,
    pub filter: Filter,
    /// A built-in order such as `name`, or the id of a custom field. Empty is the usual order.
    pub sort: String,
    pub descending: bool,
    /// The `next` of the page before.
    pub after: Option<String>,
    /// 0 means the usual 50.
    pub limit: usize,
}

/// Part of a list. `next` asks for the part after it and is None at the end.
#[derive(Debug, Clone, Serialize)]
pub struct Page<T> {
    pub rows: Vec<T>,
    pub next: Option<String>,
}
