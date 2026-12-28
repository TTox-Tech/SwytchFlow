//! Filters: rules a person picks from lists, turned into one condition of a query. What was typed
//! only ever goes in as a value, never as SQL.

use super::fields::{Field, FieldKind};
use super::kernel::{day, line, Filter, Op, Rule};
use anyhow::{ensure, Context, Result};
use rusqlite::types::Value as Sql;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Text,
    Number,
    /// A day or a moment; only its day counts.
    Day,
    /// A list of words.
    Tags,
}

/// Something a list can be filtered by: its name, what it holds, and its expression.
pub type Column = (&'static str, Kind, &'static str);

const RULES: usize = 20;

/// Is a custom field needed to read this filter?
pub fn needs_fields(f: &Filter, columns: &[Column]) -> bool {
    f.rules.iter().any(|r| !columns.iter().any(|c| c.0 == r.field))
}

/// The filter as one condition, with its values added to `args`. None when there is no rule.
pub fn sql(f: &Filter, columns: &[Column], fields: &[Field], args: &mut Vec<Sql>) -> Result<Option<String>> {
    ensure!(f.rules.len() <= RULES, "At most {RULES} rules.");
    let all = f.rules.iter().map(|r| one(r, columns, fields, args)).collect::<Result<Vec<_>>>()?;
    Ok((!all.is_empty()).then(|| format!("({})", all.join(if f.any { " OR " } else { " AND " }))))
}

fn one(r: &Rule, columns: &[Column], fields: &[Field], args: &mut Vec<Sql>) -> Result<String> {
    let mut arg = |v: Sql| {
        args.push(v);
        format!("?{}", args.len())
    };
    let (kind, of) = match columns.iter().find(|c| c.0 == r.field) {
        Some((_, kind, of)) => (*kind, (*of).to_owned()),
        None => {
            let f = fields.iter().find(|f| f.id == r.field && !f.removed).context("This filter uses a field that is not there any more. Take that rule out.")?;
            let kind = match f.kind { FieldKind::Number => Kind::Number, FieldKind::Date => Kind::Day, _ => Kind::Text };
            (kind, format!("json_extract(r.fields, {})", arg(format!("$.\"{}\"", f.id).into())))
        }
    };
    let of = format!("coalesce({of}, '')");
    let text = || -> Result<Sql> {
        let v = line("The filter", &r.value, 200)?;
        ensure!(!v.is_empty(), "Fill in every rule of the filter.");
        Ok(v.into())
    };
    let number = || r.value.replace(',', "").trim().parse::<f64>().ok().filter(|n| n.is_finite()).context("Write a number in the filter.");
    let days = || r.value.trim().parse::<u16>().context("Write a number of days in the filter.");
    let on = |d: &str| format!("({of} <> '' AND substr({of}, 1, 10) {d})");
    Ok(match (kind, r.op) {
        (Kind::Tags, Op::Empty) => format!("{of} = '[]'"),
        (Kind::Tags, Op::Filled) => format!("{of} <> '[]'"),
        (_, Op::Empty) => format!("{of} = ''"),
        (_, Op::Filled) => format!("{of} <> ''"),
        (Kind::Tags, Op::Has) => format!("EXISTS (SELECT 1 FROM json_each({of}) WHERE fold(value) = fold({}))", arg(text()?)),
        (Kind::Tags, Op::HasNot) => format!("NOT EXISTS (SELECT 1 FROM json_each({of}) WHERE fold(value) = fold({}))", arg(text()?)),
        (Kind::Text, Op::Has) => format!("instr(fold({of}), fold({})) > 0", arg(text()?)),
        (Kind::Text, Op::HasNot) => format!("instr(fold({of}), fold({})) = 0", arg(text()?)),
        (Kind::Text, Op::Is) => format!("fold({of}) = fold({})", arg(text()?)),
        (Kind::Text, Op::IsNot) => format!("fold({of}) <> fold({})", arg(text()?)),
        (Kind::Number, Op::Is | Op::More | Op::Less) => {
            let than = match r.op { Op::Is => "=", Op::More => ">", _ => "<" };
            format!("({of} <> '' AND CAST({of} AS REAL) {than} {})", arg(Sql::Real(number()?)))
        }
        (Kind::Day, Op::Is) => on(&format!("= {}", arg(day(&r.value)?.into()))),
        (Kind::Day, Op::Before) => on(&format!("< {}", arg(day(&r.value)?.into()))),
        (Kind::Day, Op::After) => on(&format!("> {}", arg(day(&r.value)?.into()))),
        // Counted from today on this computer, each time the list is read.
        (Kind::Day, Op::Older) => on(&format!("< date('now', 'localtime', {})", arg(format!("-{} days", days()?).into()))),
        (Kind::Day, Op::Within) => on(&format!("BETWEEN date('now', 'localtime', {}) AND date('now', 'localtime')", arg(format!("-{} days", days()?).into()))),
        (Kind::Day, Op::Ahead) => on(&format!("BETWEEN date('now', 'localtime') AND date('now', 'localtime', {})", arg(format!("+{} days", days()?).into()))),
        _ => anyhow::bail!("That rule does not fit what it is about."),
    })
}
