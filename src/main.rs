use swytchflow::{Result, Store};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [file, name, cmd, rest @ ..] = args.as_slice() else {
        return Err(
            "Usage: swytchflow DATABASE WORKSPACE setup|brand|select|preview|show [fields]".into(),
        );
    };
    let mut db = Store::open(file)?;
    match (cmd.as_str(), rest) {
        ("setup", [locale, currency, zone, start, end]) => {
            db.setup(name, locale, currency, zone, start.parse()?, end.parse()?)?
        }
        ("edit", [rev, l, c, z, s, e]) => {
            db.workspace(name)?
                .edit(rev.parse()?, l, c, z, s.parse()?, e.parse()?)?
        }
        ("brand", [brand, email, address, alias]) => db
            .workspace(name)?
            .add_brand(brand, email, address, alias)?,
        ("select", [brand, revision]) => db.workspace(name)?.select(brand, revision.parse()?)?,
        ("preview", [profession]) => println!("{}", db.workspace(name)?.preview(profession)?),
        ("show", []) => (),
        _ => return Err("Check command fields in README.md".into()),
    }
    let w = db.workspace(name)?;
    println!(
        "{} · revision {} · {} · live contacts {}",
        w.settings()?,
        w.revision()?,
        w.active()?.as_deref().unwrap_or("Draft only"),
        w.live_contacts()?
    );
    Ok(())
}
