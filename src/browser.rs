//! Where links open: the browser set in Settings (a command, such as one for a work
//! profile), else the system's default. On Linux the default is asked of `xdg-open`,
//! which goes by the desktop's own setting; the generic opener eframe uses reads
//! `xdg-settings` first, which is often a browser the desktop no longer uses.

use std::process::{Command, Stdio};

/// Open `url` with the command `with` (the link added at the end, or put where `%s`
/// is), or the system's way when it's empty. False when it's left to eframe's opener:
/// no command set (not on Linux), or the command couldn't be started.
pub fn open(url: &str, with: &str) -> bool {
    let args = if with.trim().is_empty() {
        if !cfg!(all(unix, not(target_os = "macos"))) {
            return false;
        }
        vec!["xdg-open".to_string(), url.to_string()]
    } else {
        command(with, url)
    };
    let Some((program, rest)) = args.split_first() else { return false };
    match Command::new(program).args(rest).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        Ok(mut child) => {
            // Waited on aside, so it doesn't linger as a zombie once it exits.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            true
        }
        Err(e) => {
            log_warn!("could not open a link with {program}: {e}");
            false
        }
    }
}

/// The words of `with` (quotes keep spaces in one, a backslash is just a backslash so
/// Windows paths stay whole), with `url` in place of `%s`, or added at the end.
fn command(with: &str, url: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut quote = None;
    for ch in with.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => word.push(c),
            (None, '"' | '\'') => {
                quote = Some(ch);
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            (None, c) => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }
    if words.iter().any(|w| w.contains("%s")) {
        words.iter().map(|w| w.replace("%s", url)).collect()
    } else {
        words.push(url.to_string());
        words
    }
}

#[cfg(test)]
mod tests {
    use super::command;

    #[test]
    fn a_command_gets_the_link() {
        let url = "https://example.com/a?b=c";
        assert_eq!(command("firefox", url), ["firefox", url]);
        assert_eq!(
            command(r#"google-chrome --profile-directory="Profile 1""#, url),
            ["google-chrome", "--profile-directory=Profile 1", url]
        );
        assert_eq!(command("open -a 'Google Chrome'", url), ["open", "-a", "Google Chrome", url]);
        assert_eq!(
            command(r#""C:\Program Files\Google\Chrome\Application\chrome.exe" --new-window"#, url),
            [r"C:\Program Files\Google\Chrome\Application\chrome.exe", "--new-window", url]
        );
        assert_eq!(command("chromium --app=%s --incognito", url), ["chromium", &format!("--app={url}"), "--incognito"]);
        assert_eq!(command(r#"x "" y"#, url), ["x", "", "y", url]);
    }
}
