//! API keys in the OS keychain (Windows Credential Manager). Never on disk or in the DB.

const SERVICE: &str = "typedown";

/// Services that take an API key.
pub const SERVICES: [&str; 2] = ["gemini", "mistral"];

fn entry(service: &str) -> Result<keyring::Entry, String> {
  if !SERVICES.contains(&service) {
    return Err(format!("unknown service: {service}"));
  }
  keyring::Entry::new(SERVICE, service).map_err(|e| e.to_string())
}

/// Stores `key`, or removes the stored key when it is blank.
pub fn set(service: &str, key: &str) -> Result<(), String> {
  let entry = entry(service)?;
  let key = key.trim();
  if key.is_empty() {
    return match entry.delete_credential() {
      Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
      Err(e) => Err(e.to_string()),
    };
  }
  entry.set_password(key).map_err(|e| e.to_string())
}

pub fn get(service: &str) -> Option<String> {
  entry(service).ok()?.get_password().ok()
}
