//! Safe profile core. Microsoft credentials are never collected or stored here.
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind { Offline, MicrosoftManaged }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountProfile {
    pub id: String,
    pub label: String,
    pub kind: AccountKind,
    pub offline_username: Option<String>,
}

impl AccountProfile {
    pub fn offline(id: impl Into<String>, username: impl Into<String>) -> Self {
        let username = username.into();
        Self { id: id.into(), label: username.clone(), kind: AccountKind::Offline, offline_username: Some(username) }
    }
    /// Display-only reference to an account already managed by Horizon.
    pub fn microsoft_managed(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), kind: AccountKind::MicrosoftManaged, offline_username: None }
    }
    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.id.trim().is_empty() || self.id.len() > 64 { return Err(ProfileError::InvalidId); }
        if self.label.trim().is_empty() || self.label.chars().count() > 48 { return Err(ProfileError::InvalidLabel); }
        match (&self.kind, &self.offline_username) {
            (AccountKind::Offline, Some(name)) if valid_offline_name(name) => Ok(()),
            (AccountKind::Offline, _) => Err(ProfileError::InvalidOfflineUsername),
            (AccountKind::MicrosoftManaged, None) => Ok(()),
            (AccountKind::MicrosoftManaged, Some(_)) => Err(ProfileError::UnexpectedOfflineUsername),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    InvalidId, InvalidLabel, InvalidOfflineUsername, UnexpectedOfflineUsername,
    DuplicateId, TooManyProfiles, Io(String), InvalidData(String),
}
impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId => write!(f, "Profile ID must contain 1–64 non-space characters"),
            Self::InvalidLabel => write!(f, "Profile label must contain 1–48 characters"),
            Self::InvalidOfflineUsername => write!(f, "Offline username must be 3–16 ASCII letters, digits, or underscores"),
            Self::UnexpectedOfflineUsername => write!(f, "Microsoft-managed profiles cannot contain an offline username"),
            Self::DuplicateId => write!(f, "A profile with this ID already exists"),
            Self::TooManyProfiles => write!(f, "The profile limit is 32"),
            Self::Io(message) => write!(f, "Profile storage error: {message}"),
            Self::InvalidData(message) => write!(f, "Invalid profile data: {message}"),
        }
    }
}
impl std::error::Error for ProfileError {}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileStore {
    pub profiles: Vec<AccountProfile>,
    pub selected_profile_id: Option<String>,
}
impl ProfileStore {
    pub fn add(&mut self, profile: AccountProfile) -> Result<(), ProfileError> {
        profile.validate()?;
        if self.profiles.len() >= 32 { return Err(ProfileError::TooManyProfiles); }
        if self.profiles.iter().any(|p| p.id == profile.id) { return Err(ProfileError::DuplicateId); }
        self.profiles.push(profile);
        Ok(())
    }
    pub fn remove(&mut self, id: &str) -> bool {
        let old_len = self.profiles.len();
        self.profiles.retain(|p| p.id != id);
        if self.selected_profile_id.as_deref() == Some(id) { self.selected_profile_id = None; }
        self.profiles.len() != old_len
    }
    pub fn select(&mut self, id: &str) -> Result<(), ProfileError> {
        if self.profiles.iter().any(|p| p.id == id) { self.selected_profile_id = Some(id.to_owned()); Ok(()) }
        else { Err(ProfileError::InvalidId) }
    }
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ProfileError> {
        let bytes = fs::read(path).map_err(|e| ProfileError::Io(e.to_string()))?;
        let store: Self = serde_json::from_slice(&bytes).map_err(|e| ProfileError::InvalidData(e.to_string()))?;
        store.validate()?;
        Ok(store)
    }
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), ProfileError> {
        self.validate()?;
        let path = path.as_ref();
        let mut temp = path.as_os_str().to_os_string();
        temp.push(".tmp");
        let temp = std::path::PathBuf::from(temp);
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| ProfileError::InvalidData(e.to_string()))?;
        fs::write(&temp, bytes).map_err(|e| ProfileError::Io(e.to_string()))?;
        fs::rename(&temp, path).map_err(|e| ProfileError::Io(e.to_string()))
    }
    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.profiles.len() > 32 { return Err(ProfileError::TooManyProfiles); }
        for (i, profile) in self.profiles.iter().enumerate() {
            profile.validate()?;
            if self.profiles[..i].iter().any(|p| p.id == profile.id) { return Err(ProfileError::DuplicateId); }
        }
        if let Some(id) = &self.selected_profile_id {
            if !self.profiles.iter().any(|p| &p.id == id) { return Err(ProfileError::InvalidId); }
        }
        Ok(())
    }
}
fn valid_offline_name(name: &str) -> bool {
    (3..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn adds_and_selects_offline_profile() {
        let mut store = ProfileStore::default();
        store.add(AccountProfile::offline("local-1", "Alex_123")).unwrap();
        store.select("local-1").unwrap();
        assert_eq!(store.selected_profile_id.as_deref(), Some("local-1"));
    }
    #[test] fn rejects_invalid_offline_names() {
        let mut store = ProfileStore::default();
        assert_eq!(store.add(AccountProfile::offline("bad", "not a valid name")), Err(ProfileError::InvalidOfflineUsername));
    }
    #[test] fn rejects_duplicate_ids() {
        let mut store = ProfileStore::default();
        store.add(AccountProfile::offline("same", "Alex123")).unwrap();
        assert_eq!(store.add(AccountProfile::offline("same", "Steve123")), Err(ProfileError::DuplicateId));
    }
    #[test] fn removing_selected_profile_clears_selection() {
        let mut store = ProfileStore::default();
        store.add(AccountProfile::offline("local-1", "Alex123")).unwrap();
        store.select("local-1").unwrap();
        assert!(store.remove("local-1"));
        assert_eq!(store.selected_profile_id, None);
    }
    #[test] fn round_trips_store() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profiles.json");
        let mut store = ProfileStore::default();
        store.add(AccountProfile::offline("local-1", "Alex123")).unwrap();
        store.save(&path).unwrap();
        assert_eq!(ProfileStore::load(&path).unwrap(), store);
    }
}
