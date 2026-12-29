// The assistant's gateway key.
use super::*;

/// Connect only to the selected built-in loopback port. No credentials or HTTP.
#[tauri::command]
pub(crate) async fn agent_port_open(which: String) -> R<bool> {
    blocking(move || {
        let agent = agent::Agent::parse(&which).map_err(e)?;
        Ok(agent.port_open())
    })
    .await
}

#[tauri::command]
pub(crate) async fn agent_key_status(which: String) -> R<bool> {
    blocking(move || {
        let a = agent::Agent::parse(&which).map_err(e)?;
        Ok(vault::secret_get(a.key_name()).map_err(e)?.is_some())
    })
    .await
}

#[tauri::command]
pub(crate) async fn forget_agent_key(which: String) -> R<()> {
    blocking(move || {
        let a = agent::Agent::parse(&which).map_err(e)?;
        let _lease = swytchflow_core::lease::Lease::take(&ctx()?.data_dir).map_err(e)?;
        vault::secret_delete(a.key_name()).map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn test_agent(which: String) -> R<()> {
    let a = agent::Agent::parse(&which).map_err(e)?;
    blocking(move || {
        let key = vault::secret_get(a.key_name()).map_err(e)?.ok_or("Save a gateway key first.")?;
        agent::probe(a, &key).map_err(e)
    })
    .await
}

/// Save the local assistant's API key in the keychain. The window never reads it back.
#[tauri::command]
pub(crate) async fn save_agent_key(which: String, key: String) -> R<()> {
    blocking(move || save_agent_key_now(&which, &key)).await
}

pub(crate) fn save_agent_key_now(which: &str, key: &str) -> R<()> {
    let a = agent::Agent::parse(which).map_err(e)?;
    let k = key.trim();
    if k.is_empty() {
        return Err("Enter the assistant's API key.".into());
    }
    let _lease = swytchflow_core::lease::Lease::take(&ctx()?.data_dir).map_err(e)?;
    vault::secret_set(a.key_name(), k).map_err(e)
}
