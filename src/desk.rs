use super::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Action {
    List,
    Open,
    Create {
        locale: String,
        currency: String,
        zone: String,
        start: u16,
        end: u16,
    },
    Edit {
        rev: i64,
        locale: String,
        currency: String,
        zone: String,
        start: u16,
        end: u16,
    },
    Brand {
        brand: String,
        email: String,
        address: String,
        alias: String,
    },
    Identity {
        rev: i64,
        brand: String,
        email: String,
        address: String,
        alias: String,
    },
    Select {
        brand: String,
        rev: i64,
    },
    Layout {
        fields: Vec<String>,
        rev: i64,
    },
    Decide {
        digest: String,
        approve: bool,
    },
    Sample {
        profession: String,
    },
}

impl Store {
    pub fn desktop(&mut self, input: &str) -> Result<Value> {
        require(input.len() <= 4096)?;
        let mut v: Value = serde_json::from_str(input)?;
        let name = v
            .as_object_mut()
            .ok_or("Expected object")?
            .remove("workspace")
            .unwrap_or_default();
        let name = name.as_str().unwrap_or_default();
        let action: Action = serde_json::from_value(v)?;
        if matches!(action, Action::List) {
            let mut q = self
                .0
                .prepare("SELECT name FROM workspaces ORDER BY id IS (SELECT ws FROM desktop_session WHERE slot=1) DESC,name")?;
            let names = q
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            return Ok(json!({"names":names}));
        }
        if let Action::Create {
            locale,
            currency,
            zone,
            start,
            end,
        } = &action
        {
            self.setup(name, locale, currency, zone, *start, *end)?;
        }
        let w = self.workspace(name)?;
        let mut sample = None;
        match action {
            Action::List | Action::Open | Action::Create { .. } => (),
            Action::Edit {
                rev,
                locale,
                currency,
                zone,
                start,
                end,
            } => w.edit(rev, &locale, &currency, &zone, start, end)?,
            Action::Brand {
                brand,
                email,
                address,
                alias,
            } => w.add_brand(&brand, &email, &address, &alias)?,
            Action::Identity {
                rev,
                brand,
                email,
                address,
                alias,
            } => w.update_brand(rev, &brand, &email, &address, &alias)?,
            Action::Select { brand, rev } => w.select(&brand, rev)?,
            Action::Sample { profession } => sample = Some(w.preview(&profession)?),
            Action::Layout { fields, rev } => w.layout(fields, rev)?,
            Action::Decide { digest, approve } => w.decide(&digest, approve)?,
        }
        let tx = self.0.unchecked_transaction()?;
        tx.execute("INSERT INTO desktop_session VALUES(1,?) ON CONFLICT(slot) DO UPDATE SET ws=excluded.ws WHERE ws!=excluded.ws",[w.1])?;
        let mut state = w.snapshot(name)?;
        state["sample"] = json!(sample);
        tx.commit()?;
        Ok(state)
    }
}
impl Workspace<'_> {
    fn layout(&self, fields: Vec<String>, rev: i64) -> Result<()> {
        require(
            (1..i64::MAX).contains(&rev)
                && fields.first().is_some_and(|f| f == "Name")
                && fields.iter().enumerate().all(|(i, f)| {
                    matches!(f.as_str(), "Name" | "Email" | "Phone" | "Company")
                        && !fields[..i].contains(f)
                }),
        )?;
        let tx = self.0.unchecked_transaction()?;
        let brand = self.active()?.ok_or("Select a brand first")?;
        let data = serde_json::to_string(&fields)?;
        if rev+1==self.revision()? && tx.query_row("SELECT EXISTS(SELECT 1 FROM layouts WHERE ws=? AND brand=? AND rev=? AND fields=?)",params![self.1,brand,rev+1,data],|r|r.get::<_,bool>(0))?{return Ok(())}
        require(
            tx.execute(
                "UPDATE workspaces SET revision=revision+1 WHERE id=? AND revision=?",
                params![self.1, rev],
            )? == 1,
        )?;
        tx.execute(
            "INSERT INTO layouts VALUES(?,?,?,?)",
            params![self.1, brand, rev + 1, data],
        )?;
        tx.commit()?;
        Ok(())
    }
    fn fields(&self, brand: &str) -> Result<Vec<String>> {
        let data:String=self.0.query_row("SELECT coalesce((SELECT fields FROM layouts WHERE ws=? AND brand=? ORDER BY rev DESC LIMIT 1),'[\"Name\",\"Email\"]')",params![self.1,brand],|r|r.get(0))?;
        Ok(serde_json::from_str(&data)?)
    }
    fn plan(&self) -> Result<Value> {
        let name: String =
            self.0
                .query_row("SELECT name FROM workspaces WHERE id=?", [self.1], |r| {
                    r.get(0)
                })?;
        let identity=self.0.query_row("SELECT b.name,email,address,alias FROM brands b JOIN selection s USING(ws,name) WHERE ws=?",[self.1],|r|Ok(json!({"brand":r.get::<_,String>(0)?,"email":r.get::<_,String>(1)?,"address":r.get::<_,String>(2)?,"alias":r.get::<_,String>(3)?})))?;
        Ok(
            json!({"workspace":name,"revision":self.revision()?,"settings":self.settings()?,"identity":identity,"entity":"Contact","fields":self.fields(identity["brand"].as_str().ok_or("Missing brand")?)?,"action":"local-layout-v1"}),
        )
    }
    fn digest(plan: &Value) -> String {
        format!("{:x}", Sha256::digest(plan.to_string()))
    }
    fn decide(&self, digest: &str, approve: bool) -> Result<()> {
        let tx = self.0.unchecked_transaction()?;
        let plan = self.plan()?;
        require(Self::digest(&plan) == digest)?;
        tx.execute(
            "INSERT INTO decisions VALUES(?,?,?,?,unixepoch()) ON CONFLICT(ws,digest) DO NOTHING",
            params![self.1, digest, plan.to_string(), approve],
        )?;
        require(self.decision(digest)? == Some(approve))?;
        tx.commit()?;
        Ok(())
    }
    fn decision(&self, digest: &str) -> Result<Option<bool>> {
        use rusqlite::OptionalExtension;
        Ok(self.0.query_row("SELECT approved FROM decisions WHERE ws=? AND digest=? AND at>unixepoch()-86400 AND at<=unixepoch()",params![self.1,digest],|r|r.get(0)).optional()?)
    }
    fn snapshot(&self, name: &str) -> Result<Value> {
        let mut q = self
            .0
            .prepare("SELECT name FROM brands WHERE ws=? ORDER BY name")?;
        let brands = q
            .query_map([self.1], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut v = json!({"workspace":name,"brands":brands,"rev":self.revision()?,"settings":self.settings()?,"count":self.live_contacts()?});
        if self.active()?.is_some() {
            let plan = self.plan()?;
            let hash = Self::digest(&plan);
            v["decision"] = json!(self.decision(&hash)?);
            v["expired"] = json!(
                v["decision"].is_null()
                    && self.0.query_row(
                        "SELECT EXISTS(SELECT 1 FROM decisions WHERE ws=? AND digest=?)",
                        params![self.1, hash],
                        |r| r.get::<_, bool>(0)
                    )?
            );
            v["plan"] = plan;
            v["digest"] = json!(hash);
        }
        Ok(v)
    }
}
#[test]
fn exact_review() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("A", "en-IN", "INR", "UTC", 1, 2)?;
    let w = db.workspace("A")?;
    w.add_brand("East", "hi@example.org", "Studio", "Office")?;
    w.select("East", 1)?;
    let digest = Workspace::digest(&w.plan()?);
    w.decide(&digest, true)?;
    assert!(w.decide(&digest, false).is_err());
    assert!(w.layout(vec!["Email".into()], 2).is_err());
    for _ in 0..2 {
        w.layout(vec!["Name".into()], 2)?;
    }
    assert!(w.decide(&digest, true).is_err());
    let new = Workspace::digest(&w.plan()?);
    w.decide(&new, false)?;
    assert_eq!(w.decision(&new)?, Some(false));
    db.0.execute("UPDATE decisions SET at=0", [])?;
    assert_eq!(w.decision(&new)?, None);
    assert!(w.decide(&new, true).is_err());
    Ok(())
}
#[test]
fn expired_review_requires_new_version() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("A", "hi-IN", "INR", "UTC", 10, 20)?;
    let w = db.workspace("A")?;
    w.add_brand("B", "b@example.org", "Town", "Desk")?;
    w.select("B", 1)?;
    let old = Workspace::digest(&w.plan()?);
    w.decide(&old, true)?;
    db.0.execute_batch("UPDATE decisions SET at=0")?;
    assert_eq!(w.snapshot("A")?["expired"], true);
    w.layout(vec!["Name".into()], 2)?;
    assert_eq!(w.snapshot("A")?["expired"], false);
    Ok(())
}
#[test]
fn identity_change_invalidates_review() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("Studio", "en-IN", "INR", "UTC", 10, 20)?;
    let w = db.workspace("Studio")?;
    w.add_brand("A", "a@example.org", "Town", "East")?;
    w.select("A", 1)?;
    let old = Workspace::digest(&w.plan()?);
    w.decide(&old, true)?;
    assert!(w.update_brand(2, "A", "bad", "City", "West").is_err());
    w.update_brand(2, "A", "new@example.org", "City", "West")?;
    assert!(w.decide(&old, true).is_err());
    assert_eq!(w.plan()?["identity"]["alias"], "West");
    Ok(())
}
