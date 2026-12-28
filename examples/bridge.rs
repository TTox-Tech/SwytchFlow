use swytchflow::{Result, Store};
fn main() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    for line in std::io::stdin().lines() {
        println!("{}", serde_json::to_string(&db.desktop(&line?).ok())?);
    }
    Ok(())
}
