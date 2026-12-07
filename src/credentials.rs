//! Stored passwords, kept in the OS keychain: one secret per source (an Xtream Codes
//! password, or a playlist link that carries a login), by the source's id.

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};

const SERVICE: &str = "drift";
/// One keychain item holds every secret, so macOS asks for access once, not once
/// per source.
const ACCOUNT: &str = "logins";
/// Windows' credential store takes at most 2560 bytes a secret (1280 UTF-16
/// characters), less than a refresh token can be (a personal account's is). There,
/// logins longer than this are kept in numbered parts (`logins.1`, `logins.2`, …),
/// with `logins` saying how many there are.
const PART: usize = 1200;
/// Only Windows' store needs the parts: elsewhere every item is one more access to
/// ask for, so the logins stay in one.
const IN_PARTS: bool = cfg!(windows);
/// What `logins` holds when the logins are kept in parts: this and their count.
const PARTS: &str = "parts:";
/// At most this many parts are looked for when old ones are cleared away.
const MAX_PARTS: usize = 64;
/// The platform's secure store, installed as keyring-core's default once. Tests get
/// an in-memory one: they never touch (or prompt for) the real keychain.
static STORE: LazyLock<Result<(), keyring_core::Error>> = LazyLock::new(|| {
    #[cfg(test)]
    let store = keyring_core::mock::Store::new()?;
    #[cfg(all(not(test), target_os = "macos"))]
    let store = apple_native_keyring_store::keychain::Store::new()?;
    #[cfg(all(not(test), windows))]
    let store = windows_native_keyring_store::Store::new()?;
    #[cfg(all(not(test), unix, not(target_os = "macos")))]
    let store = dbus_secret_service_keyring_store::Store::new()?;
    keyring_core::set_default_store(store);
    Ok(())
});

/// The stored logins, read from the keychain on first use and kept here after.
static LOGINS: Mutex<Option<Logins>> = Mutex::new(None);

/// Each source's secret by its login key, kept as one JSON object
/// (`{"<source id>": "<secret>"}`).
#[derive(Default, Clone, PartialEq, Debug)]
struct Logins(BTreeMap<String, String>);

impl Logins {
    fn to_json(&self) -> String {
        serde_json::json!(self.0).to_string()
    }

    /// Every login in the item; fields that aren't text are skipped.
    fn from_json(text: &str) -> Logins {
        let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let logins = v.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())));
        Logins(logins.collect())
    }
}

fn entry_for(account: &str) -> Option<keyring_core::Entry> {
    if let Err(e) = &*STORE {
        log_warn!("no keychain available: {e}");
        return None;
    }
    keyring_core::Entry::new(SERVICE, account).ok()
}

/// Run `f` on the logins, reading them from the keychain the first time.
fn with_logins<R>(f: impl FnOnce(&mut Logins) -> R) -> R {
    let mut logins = LOGINS.lock().unwrap_or_else(|e| e.into_inner());
    f(logins.get_or_insert_with(read))
}

fn part_name(n: usize) -> String {
    format!("{ACCOUNT}.{n}")
}

/// The text of a keychain item, if it's there.
fn get(account: &str) -> Option<String> {
    match entry_for(account)?.get_password() {
        Ok(text) => Some(text),
        Err(keyring_core::Error::NoEntry) => None,
        Err(e) => {
            log_warn!("could not read logins from the keychain: {e}");
            None
        }
    }
}

fn read() -> Logins {
    let Some(text) = get(ACCOUNT) else { return Logins::default() };
    let Some(count) = text.strip_prefix(PARTS).and_then(|n| n.parse::<usize>().ok()) else {
        return Logins::from_json(&text);
    };
    let mut whole = String::new();
    for n in 1..=count.min(MAX_PARTS) {
        match get(&part_name(n)) {
            Some(part) => whole.push_str(&part),
            None => {
                log_warn!("a part of the logins is missing from the keychain");
                return Logins::default();
            }
        }
    }
    Logins::from_json(&whole)
}

/// The logins as the keychain items to write: one, or the count and the parts.
fn split(json: &str, in_parts: bool) -> Vec<String> {
    if !in_parts || json.chars().count() <= PART {
        return vec![json.to_string()];
    }
    let chars: Vec<char> = json.chars().collect();
    let parts: Vec<String> = chars.chunks(PART).map(|c| c.iter().collect()).collect();
    std::iter::once(format!("{PARTS}{}", parts.len())).chain(parts).collect()
}

fn set(account: &str, text: Option<&str>) {
    let Some(entry) = entry_for(account) else { return };
    let result = match text {
        Some(text) => entry.set_password(text),
        None => entry.delete_credential(),
    };
    match result {
        Ok(()) | Err(keyring_core::Error::NoEntry) => {}
        Err(e) => log_warn!("could not save logins to the keychain: {e}"),
    }
}

fn write(logins: &Logins) {
    let items = if *logins == Logins::default() { Vec::new() } else { split(&logins.to_json(), IN_PARTS) };
    // The parts first, then what says how many: a half-done write leaves the old count.
    for (n, part) in items.iter().enumerate().skip(1) {
        set(&part_name(n), Some(part));
    }
    set(ACCOUNT, items.first().map(String::as_str));
    // Parts left from a longer save before.
    for n in items.len().max(1)..=MAX_PARTS {
        if get(&part_name(n)).is_none() {
            break;
        }
        set(&part_name(n), None);
    }
}

/// Change the logins and save them (only if they changed: every write to the
/// keychain may ask for access again).
fn update(f: impl FnOnce(&mut Logins)) {
    with_logins(|logins| {
        let before = logins.clone();
        f(logins);
        if *logins != before {
            write(logins);
        }
    });
}

/// The stored secret of source `id`, if any.
pub fn load(id: &str) -> Option<String> {
    with_logins(|l| l.0.get(id).cloned())
}

pub fn save(id: &str, secret: &str) {
    update(|l| {
        l.0.insert(id.to_string(), secret.to_string());
    });
}

pub fn clear(id: &str) {
    update(|l| {
        l.0.remove(id);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logins_round_trip() {
        let both = Logins([("a1".to_string(), "pw".to_string()), ("b2".to_string(), "x\"y".to_string())].into());
        assert_eq!(Logins::from_json(&both.to_json()), both);
        assert_eq!(Logins::from_json("not json"), Logins::default());
        assert_eq!(Logins::from_json(r#"{"a":"1","b":null}"#).0.len(), 1);
    }

    #[test]
    fn long_logins_are_kept_in_parts() {
        let long = "x".repeat(PART * 2 + 10);
        let items = split(&long, true);
        assert_eq!(items.len(), 4);
        assert_eq!(items[0], format!("{PARTS}3"));
        assert_eq!(items[1..].concat(), long);
        assert_eq!(split("{}", true), ["{}"]);
        // Where the store takes any length, one item.
        assert_eq!(split(&long, false), [long.as_str()]);
        // Never more than a part, whatever the characters.
        assert!(split(&"é".repeat(PART + 1), true).iter().all(|p| p.chars().count() <= PART));
    }

    #[test]
    fn saves_and_clears() {
        save("t1", "secret");
        assert_eq!(load("t1").as_deref(), Some("secret"));
        clear("t1");
        assert_eq!(load("t1"), None);
    }
}
