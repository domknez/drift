//! Messages the user saved ("Save message"), kept in `saved.json` next to the
//! settings: what each says and where, so the list shows them without loading
//! their conversations, and a click opens each where it was written.

use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedMessage {
    pub conversation: String,
    pub message: String,
    /// In a channel, the post whose thread the message is in.
    pub root: Option<String>,
    pub author: String,
    /// When it was written (Unix ms).
    pub at: i64,
    pub text: String,
    /// Where it was written: a channel, a chat's name.
    pub place: String,
    /// When it was saved (Unix ms).
    pub saved_at: i64,
}

/// The messages saved, the latest saved first.
#[derive(Default)]
pub struct Saved {
    list: Vec<SavedMessage>,
    /// The file changes are saved to; None keeps them in memory.
    file: Option<PathBuf>,
}

impl Saved {
    pub fn load() -> Saved {
        let file = crate::settings::dir().map(|d| d.join("saved.json"));
        Saved { list: file.as_deref().map(read).unwrap_or_default(), file }
    }

    pub fn list(&self) -> &[SavedMessage] {
        &self.list
    }

    pub fn ids(&self) -> HashSet<String> {
        self.list.iter().map(|s| s.message.clone()).collect()
    }

    pub fn add(&mut self, saved: SavedMessage) {
        self.list.retain(|s| s.message != saved.message);
        self.list.insert(0, saved);
        self.save();
    }

    pub fn remove(&mut self, message: &str) {
        let before = self.list.len();
        self.list.retain(|s| s.message != message);
        if self.list.len() != before {
            self.save();
        }
    }

    fn save(&self) {
        let Some(path) = &self.file else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = write(path, &self.list) {
            log_warn!("could not save the saved messages to {}: {e}", path.display());
        }
    }
}

fn read(path: &Path) -> Vec<SavedMessage> {
    let Some(Value::Array(items)) = std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()) else { return Vec::new() };
    let mut list: Vec<SavedMessage> = items
        .iter()
        .filter_map(|v| {
            let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
            Some(SavedMessage {
                conversation: s("conversation")?,
                message: s("message")?,
                root: s("root"),
                author: s("author").unwrap_or_default(),
                at: v.get("at").and_then(Value::as_i64).unwrap_or(0),
                text: s("text").unwrap_or_default(),
                place: s("place").unwrap_or_default(),
                saved_at: v.get("saved_at").and_then(Value::as_i64).unwrap_or(0),
            })
        })
        .collect();
    list.sort_by_key(|s| std::cmp::Reverse(s.saved_at));
    list
}

/// Write the list to `path`, or remove the file when it's empty.
fn write(path: &Path, list: &[SavedMessage]) -> std::io::Result<()> {
    if list.is_empty() {
        return match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let items: Vec<Value> = list
        .iter()
        .map(|s| {
            json!({
                "conversation": s.conversation, "message": s.message, "root": s.root, "author": s.author,
                "at": s.at, "text": s.text, "place": s.place, "saved_at": s.saved_at,
            })
        })
        .collect();
    let part = path.with_extension("json.part");
    std::fs::write(&part, serde_json::to_vec_pretty(&items)?)?;
    std::fs::rename(&part, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, saved_at: i64) -> SavedMessage {
        SavedMessage {
            conversation: "19:c".into(),
            message: id.into(),
            root: None,
            author: "Maya".into(),
            at: 1,
            text: "hi".into(),
            place: "PR Reviews".into(),
            saved_at,
        }
    }

    #[test]
    fn kept_newest_first_and_read_back() {
        let dir = std::env::temp_dir().join(format!("drift-saved-{}", std::process::id()));
        let file = dir.join("saved.json");
        let mut saved = Saved { list: Vec::new(), file: Some(file.clone()) };
        saved.add(message("1", 10));
        saved.add(message("2", 20));
        saved.add(message("1", 30));
        assert_eq!(saved.list().iter().map(|s| s.message.as_str()).collect::<Vec<_>>(), ["1", "2"]);
        assert_eq!(read(&file), saved.list());
        saved.remove("1");
        saved.remove("2");
        assert!(!file.exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
