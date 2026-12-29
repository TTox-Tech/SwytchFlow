//! Tables from outside: reading a CSV or Excel file somebody chose, and writing a CSV.
//!
//! The file may come from anywhere, so its size is checked before it is unpacked, only text comes
//! out of it, and nothing in it is ever run: a formula cell is the value Excel saved for it.

use anyhow::{bail, ensure, Context, Result};
use calamine::{DataRef, Reader, Xlsx};
use std::io::{Cursor, Read};

/// The largest file, and what an Excel file may unpack to.
const FILE: usize = 25 << 20;
const UNPACKED: u64 = if cfg!(test) { 3 << 20 } else { 300 << 20 };
pub const ROWS: usize = 20_000;
pub const COLUMNS: usize = 200;

/// The filled rows of one table, each with its number in the file. The first one names the columns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sheet {
    /// Every sheet of an Excel file. Empty for a CSV.
    pub names: Vec<String>,
    pub name: String,
    pub head: Vec<String>,
    pub rows: Vec<(u32, Vec<String>)>,
}

/// Read a file. `name` chooses a sheet of an Excel file; without it, the first one with something in it.
pub fn read(file: &[u8], name: Option<&str>) -> Result<Sheet> {
    ensure!(file.len() <= FILE, "That file is larger than 25 MB. Split it into smaller ones.");
    let mut s = if file.starts_with(b"PK") { excel(file, name)? } else {
        ensure!(!file.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]), "This is an older or a locked Excel file. Open it in Excel and save it as .xlsx without a password.");
        Sheet { rows: csv(&text(file))?, ..Default::default() }
    };
    for (_, row) in &mut s.rows {
        // The apostrophe that `write` puts before what looks like a formula.
        row.iter_mut().for_each(|c| *c = c.trim().strip_prefix('\'').filter(|r| r.starts_with(['=', '@', '+', '-'])).unwrap_or(c.trim()).to_owned());
    }
    s.rows.retain(|(_, r)| r.iter().any(|c| !c.is_empty()));
    ensure!(!s.rows.is_empty(), "There is nothing in that file.");
    ensure!(s.rows.len() <= ROWS + 1, "At most {ROWS} rows at once. Split the file into smaller ones.");
    s.head = s.rows.remove(0).1;
    let wide = s.rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0).max(s.head.len());
    ensure!(wide <= COLUMNS, "At most {COLUMNS} columns.");
    s.head.resize(wide, String::new());
    s.rows.iter_mut().for_each(|(_, r)| r.resize(wide, String::new()));
    Ok(s)
}

/// UTF-8 or UTF-16 with a mark, UTF-8 without one, or else what Excel writes on an older Windows.
fn text(file: &[u8]) -> String {
    let plain = if std::str::from_utf8(file).is_ok() { encoding_rs::UTF_8 } else { encoding_rs::WINDOWS_1252 };
    plain.decode(file).0.into_owned()
}

/// The sign between the cells: the one the first line has most of outside quotes.
fn between(text: &str) -> char {
    let mut quoted = false;
    let first: Vec<char> = text.trim_start().chars().take_while(|c| { quoted ^= *c == '"'; quoted || *c != '\n' }).collect();
    let count = |sign: char| { let mut quoted = false; first.iter().filter(|c| { quoted ^= **c == '"'; !quoted && **c == sign }).count() };
    [',', ';', '\t', '|'].into_iter().rev().max_by_key(|s| count(*s)).unwrap_or(',')
}

fn csv(text: &str) -> Result<Vec<(u32, Vec<String>)>> {
    let sign = between(text);
    let (mut rows, mut row, mut cell) = (vec![], vec![], String::new());
    let (mut n, mut quoted) = (1u32, false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => { chars.next(); cell.push('"'); }
            '"' if quoted => quoted = false,
            _ if quoted => cell.push(c),
            '"' if cell.trim().is_empty() => { cell.clear(); quoted = true; }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' | '\r' => {
                row.push(std::mem::take(&mut cell));
                rows.push((n, std::mem::take(&mut row)));
                n += 1;
                ensure!(rows.len() <= ROWS * 2, "At most {ROWS} rows at once. Split the file into smaller ones.");
            }
            c if c == sign => row.push(std::mem::take(&mut cell)),
            c => cell.push(c),
        }
    }
    ensure!(!quoted, "A quote that opens in row {n} never closes.");
    row.push(cell);
    rows.push((n, row));
    Ok(rows)
}

fn excel(file: &[u8], name: Option<&str>) -> Result<Sheet> {
    const BAD: &str = "That Excel file can't be read. Save it again as .xlsx, or as CSV.";
    // A small file can unpack to something that fills the memory.
    let mut packed = zip::ZipArchive::new(Cursor::new(file)).context(BAD)?;
    let mut left = UNPACKED;
    for i in 0..packed.len() {
        left -= std::io::copy(&mut packed.by_index(i).context(BAD)?.take(left), &mut std::io::sink()).context(BAD)?;
        ensure!(left > 0, "That Excel file is too large. Split it into smaller ones.");
    }
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(file)).context(BAD)?;
    let names = book.sheet_names();
    let wanted: Vec<String> = match name {
        Some(n) => vec![names.iter().find(|x| *x == n).context("That sheet is not in the file.")?.clone()],
        None => names.clone(),
    };
    for name in wanted {
        // Cell by cell: one lone cell in the far corner must not make a table of billions.
        let Ok(mut cells) = book.worksheet_cells_reader(&name) else { continue };
        let mut rows: Vec<(u32, Vec<String>)> = vec![];
        while let Some(c) = cells.next_cell().context(BAD)? {
            let value = value(c.get_value());
            if value.is_empty() {
                continue;
            }
            let (y, x) = c.get_position();
            ensure!((x as usize) < COLUMNS, "At most {COLUMNS} columns.");
            if rows.last().is_none_or(|r| r.0 != y + 1) {
                rows.push((y + 1, vec![]));
                ensure!(rows.len() <= ROWS + 1, "At most {ROWS} rows at once. Split the file into smaller ones.");
            }
            let row = &mut rows.last_mut().context(BAD)?.1;
            if row.len() <= x as usize {
                row.resize(x as usize + 1, String::new());
            }
            row[x as usize] = value;
        }
        if !rows.is_empty() {
            return Ok(Sheet { names, name, rows, ..Default::default() });
        }
    }
    bail!("There is nothing in that file.")
}

fn value(v: &DataRef) -> String {
    match v {
        DataRef::Int(i) => i.to_string(),
        // Fifteen digits, as Excel shows them: 0.1 + 0.2 is 0.3, and a phone number has no exponent.
        DataRef::Float(f) => format!("{f:.14e}").parse::<f64>().unwrap_or(*f).to_string(),
        DataRef::String(s) => s.clone(),
        DataRef::SharedString(s) => (*s).to_owned(),
        DataRef::Bool(b) => if *b { "yes" } else { "no" }.into(),
        DataRef::DateTime(d) if d.is_datetime() => {
            let (y, m, d, h, min, ..) = d.to_ymd_hms_milli();
            if h == 0 && min == 0 { format!("{y:04}-{m:02}-{d:02}") } else { format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}") }
        }
        DataRef::DateTime(d) => d.as_f64().to_string(),
        DataRef::DateTimeIso(s) | DataRef::DurationIso(s) => s.clone(),
        DataRef::Error(_) | DataRef::Empty => String::new(),
    }
}

/// A CSV that Excel and Google Sheets open as it was: marked as UTF-8, so Hindi stays Hindi.
pub fn write<R: AsRef<[String]>>(rows: impl IntoIterator<Item = R>) -> String {
    let mut out = String::from("\u{FEFF}");
    for row in rows {
        let cells: Vec<String> = row.as_ref().iter().map(|c| cell(c)).collect();
        out += &cells.join(",");
        out += "\r\n";
    }
    out
}

/// A sheet would run a text that starts like a formula, so that text gets an apostrophe. A phone
/// number or a negative amount only looks like one.
fn cell(text: &str) -> String {
    let sum = text.starts_with(['=', '@', '\t', '\r']) || (text.starts_with(['+', '-']) && !text.chars().all(|c| c.is_ascii_digit() || "+-(). ".contains(c)));
    let text = if sum { format!("'{text}") } else { text.to_owned() };
    if text.contains([',', '"', '\n', '\r', ';', '\t']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn rows(file: &[u8]) -> Vec<Vec<String>> {
        let s = read(file, None).unwrap();
        std::iter::once(s.head).chain(s.rows.into_iter().map(|r| r.1)).collect()
    }

    /// The smallest file Excel would open, with these rows as the XML of one sheet.
    pub(crate) fn xlsx(data: &str) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (name, text) in [
            ("[Content_Types].xml", r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#.to_owned()),
            ("_rels/.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#.into()),
            ("xl/workbook.xml", r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Empty" sheetId="1" r:id="r1"/><sheet name="लीड्स" sheetId="2" r:id="r2"/></sheets></workbook>"#.into()),
            ("xl/_rels/workbook.xml.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="r2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#.into()),
            ("xl/styles.xml", r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#.into()),
            ("xl/worksheets/sheet1.xml", r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData/></worksheet>"#.into()),
            ("xl/worksheets/sheet2.xml", format!(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{data}</sheetData></worksheet>"#)),
        ] {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn a_csv_is_read_in_every_form_people_have() {
        assert_eq!(rows(b"Name,Note\r\n\"Rao, Asha\",\"said \"\"hi\"\"\nand left\"\r\n\r\nBen\r\n"), [["Name", "Note"], ["Rao, Asha", "said \"hi\"\nand left"], ["Ben", ""]]);
        assert_eq!(rows("\u{FEFF}नाम;फ़ोन\nआशा;९८७".as_bytes()), [["नाम", "फ़ोन"], ["आशा", "९८७"]]);
        assert_eq!(rows(b"Name\tCity\nJos\xe9\tK\xf6ln"), [["Name", "City"], ["José", "Köln"]]);
        let wide: Vec<u8> = [0xFF, 0xFE].into_iter().chain("a,b\nआ,2".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert_eq!(rows(&wide), [["a", "b"], ["आ", "2"]]);
        assert_eq!(read(b"a\n\nb", None).unwrap().rows, [(3, vec!["b".to_owned()])]);
        for bad in [&b""[..], b" \n,,\n", b"a\n\"b", b"\xD0\xCF\x11\xE0"] {
            assert!(read(bad, None).is_err());
        }
        assert!(read("a\n".repeat(ROWS + 2).as_bytes(), None).unwrap_err().to_string().contains("20000 rows"));
    }

    #[test]
    fn excel_gives_dates_phones_and_the_result_of_a_formula() {
        let file = xlsx(r#"<row r="2"><c r="A2" t="inlineStr"><is><t>नाम</t></is></c><c r="C2" t="inlineStr"><is><t>Day</t></is></c></row>
          <row r="3"><c r="A3"><v>919876543210</v></c><c r="B3"><f>0.1+0.2</f><v>0.30000000000000004</v></c><c r="C3" s="1"><v>46027</v></c><c r="D3" t="e"><v>#REF!</v></c></row>"#);
        let s = read(&file, None).unwrap();
        assert_eq!((s.names.len(), s.name.as_str(), s.rows[0].0), (2, "लीड्स", 3));
        assert_eq!(s.head, ["नाम", "", "Day"]);
        assert_eq!(s.rows[0].1, ["919876543210", "0.3", "2026-01-05"]);
        assert!(read(&file, Some("Empty")).is_err() && read(&file, Some("Other")).is_err() && read(b"PK\x03\x04 broken", None).is_err());
        assert!(read(&xlsx(r#"<row r="1048576"><c r="XFD1048576"><v>1</v></c></row>"#), None).unwrap_err().to_string().contains("200 columns"));
    }

    #[test]
    fn a_small_file_that_unpacks_to_a_huge_one_is_refused() {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        z.start_file("xl/workbook.xml", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).unwrap();
        let blank = vec![b' '; 1 << 20];
        (0..4).for_each(|_| z.write_all(&blank).unwrap());
        let file = z.finish().unwrap().into_inner();
        assert!(file.len() < 1 << 20);
        assert!(read(&file, None).unwrap_err().to_string().contains("too large"));
    }

    #[test]
    fn a_text_that_looks_like_a_formula_is_not_run() {
        let row = ["=HYPERLINK(\"http://x\")", "@SUM(A1)", "+cmd|' /C calc'!A0", "-2+3+cmd", "+91 98765 43210", "-5.50", "a;b", "आशा"].map(String::from);
        assert_eq!(write([row]), "\u{FEFF}\"'=HYPERLINK(\"\"http://x\"\")\",'@SUM(A1),'+cmd|' /C calc'!A0,'-2+3+cmd,+91 98765 43210,-5.50,\"a;b\",आशा\r\n");
    }
}
