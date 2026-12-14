use std::cell::Cell;
use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use norel_ui::norel_design::paths::{AppPaths as _, StandardAppPaths};
use norel_ui::{FieldErrors, FormValidate, RecordCoordinator, require_email, require_non_empty};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
}

impl Contact {
    pub fn new(id: u64, name: &str, email: &str, role: &str) -> Self {
        Self {
            id,
            name: name.into(),
            email: email.into(),
            role: role.into(),
        }
    }

    pub fn blank(id: u64) -> Self {
        Self::new(id, "", "", "")
    }

    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return true;
        }
        let fields = [&self.name, &self.email, &self.role];
        if q.is_ascii() && fields.iter().all(|s| s.is_ascii()) {
            let needle = q.as_bytes();
            return fields.iter().any(|s| {
                s.as_bytes()
                    .windows(needle.len())
                    .any(|w| w.eq_ignore_ascii_case(needle))
            });
        }
        let q_lower = q.to_lowercase();
        fields.iter().any(|s| s.to_lowercase().contains(&q_lower))
    }
}

impl FormValidate for Contact {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name is required");
        require_email(&mut errs, "email", &self.email, "Enter a valid email");
        require_non_empty(&mut errs, "role", &self.role, "Role is required");
        errs
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContactSort {
    #[default]
    NameAsc,
    RoleAsc,
    NewestFirst,
}

impl ContactSort {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::NameAsc => "name",
            Self::RoleAsc => "role",
            Self::NewestFirst => "newest",
        }
    }

    pub fn from_slug(slug: &str) -> Self {
        match slug {
            "role" => Self::RoleAsc,
            "newest" => Self::NewestFirst,
            _ => Self::NameAsc,
        }
    }

    pub fn cmp(self, a: &Contact, b: &Contact) -> Ordering {
        match self {
            Self::NameAsc => a
                .name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.id.cmp(&b.id)),
            Self::RoleAsc => a
                .role
                .to_lowercase()
                .cmp(&b.role.to_lowercase())
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
            Self::NewestFirst => b.id.cmp(&a.id),
        }
    }
}

pub fn sample_contacts() -> Vec<Contact> {
    vec![
        Contact::new(1, "Alice Chen", "alice@norel.dev", "Design Systems Lead"),
        Contact::new(2, "Lin Wei", "lin.wei@norel.dev", "Robotics Firmware"),
        Contact::new(3, "Maya Patel", "maya@norel.dev", "Agent Runtime"),
    ]
}

/// Checks whether `email` is already used by a different saved contact (case-insensitive).
pub fn is_email_taken(records: &[Contact], current_id: u64, email: &str) -> bool {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return false;
    }
    records
        .iter()
        .any(|c| c.id != current_id && c.email.trim().eq_ignore_ascii_case(trimmed))
}

/// Constructs a reusable [`RecordCoordinator<u64, Contact>`] with monotonic IDs and duplicate support.
pub fn build_contacts_coordinator(
    contacts: Vec<Contact>,
) -> (RecordCoordinator<u64, Contact>, Contact) {
    let start_id = contacts
        .iter()
        .map(|c| c.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let next_id = Rc::new(Cell::new(start_id));
    let id_for_blank = Rc::clone(&next_id);
    let id_for_dup = Rc::clone(&next_id);

    let (coord, initial) = RecordCoordinator::new(
        contacts,
        |c: &Contact| c.id,
        move || {
            let id = id_for_blank.get();
            id_for_blank.set(id.saturating_add(1));
            Contact::blank(id)
        },
    );
    let coord = coord.with_duplicate_factory(move |src: &Contact| {
        let id = id_for_dup.get();
        id_for_dup.set(id.saturating_add(1));
        Contact {
            id,
            name: format!("{} (Copy)", src.name),
            email: String::new(),
            role: src.role.clone(),
        }
    });
    (coord, initial)
}

/// Simple JSON file persistence for contacts (uses OS app data dir or explicit path for tests).
#[derive(Clone, Debug)]
pub struct ContactsStore {
    path: PathBuf,
}

impl ContactsStore {
    pub fn default_app_store() -> Self {
        let dir = StandardAppPaths::current()
            .data_dir("NorelContactsCrudExample")
            .unwrap_or_else(|_| std::env::temp_dir().join("norel-contacts-crud"));
        Self {
            path: dir.join("contacts.json"),
        }
    }

    #[cfg(test)]
    pub fn at_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    #[cfg(test)]
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load_or_default(&self) -> Vec<Contact> {
        self.load()
            .ok()
            .flatten()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(sample_contacts)
    }

    pub fn load(&self) -> Result<Option<Vec<Contact>>, String> {
        let raw = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("read failed: {err}")),
        };
        serde_json::from_str::<Vec<Contact>>(&raw)
            .map(Some)
            .map_err(|err| format!("parse failed: {err}"))
    }

    pub fn save(&self, contacts: &[Contact]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(contacts)
            .map_err(|err| format!("encode failed: {err}"))?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| format!("mkdir failed: {err}"))?;
        }
        let tmp = temp_sibling(&self.path);
        fs::write(&tmp, json.as_bytes()).map_err(|err| format!("write failed: {err}"))?;
        if fs::rename(&tmp, &self.path).is_err() {
            let res = fs::write(&self.path, json.as_bytes());
            let _ = fs::remove_file(&tmp);
            res.map_err(|err| format!("write failed: {err}"))?;
        }
        Ok(())
    }
}

fn temp_sibling(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_else(|| "contacts.json".into());
    name.push(format!(".tmp.{}", std::process::id()));
    path.with_file_name(name)
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
