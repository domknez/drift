//! A link's preview: which link of a message gets one, and what its page says of
//! itself (its Open Graph tags, else its title and description).

use super::text::{Block, decode};

/// What a page says of itself, shown under the message that links it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkPreview {
    pub url: String,
    /// The site's name, or its host.
    pub site: String,
    pub title: String,
    pub description: String,
    /// Its picture's address (https only).
    pub image: Option<String>,
}

/// Hosts whose pages need the user signed in (Teams, SharePoint, OneDrive): a
/// preview would only show their sign-in page.
const SIGNED_IN: &[&str] = &["teams.microsoft.com", "teams.live.com", ".sharepoint.com", "onedrive.live.com", "login.microsoftonline.com"];

/// The link of a message that gets a preview: its first https one outside code,
/// on a public site (not Teams' own pages).
pub fn first_link(body: &[Block]) -> Option<String> {
    body.iter()
        .filter_map(|b| match b {
            Block::Text(runs) => Some(runs),
            _ => None,
        })
        .flatten()
        .filter(|r| !r.span.code)
        .filter_map(|r| r.span.link.as_deref())
        .find(|url| {
            let host = host(url);
            url.starts_with("https://")
                && !host.is_empty()
                && !SIGNED_IN.iter().any(|s| host == s.trim_start_matches('.') || host.ends_with(s))
        })
        .map(str::to_string)
}

/// An address's host, lowercase ("" if it has none).
pub fn host(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_ascii_lowercase)).unwrap_or_default()
}

/// The preview a page's HTML gives, `url` being where it was read from; none
/// without a title.
pub fn parse(html: &str, url: &str) -> Option<LinkPreview> {
    // Only the head counts (and a page's body can be big).
    let head = &html[..html.find("</head>").or_else(|| html.find("<body")).unwrap_or(html.len()).min(html.len())];
    let mut meta = std::collections::HashMap::new();
    let mut rest = head;
    while let Some(at) = find_tag(rest, "meta") {
        let tag_end = rest[at..].find('>').map_or(rest.len(), |e| at + e);
        let tag = &rest[at..tag_end];
        let key = attribute(tag, "property").or_else(|| attribute(tag, "name")).map(|k| k.to_ascii_lowercase());
        if let (Some(key), Some(content)) = (key, attribute(tag, "content")) {
            meta.entry(key).or_insert(content);
        }
        rest = &rest[tag_end..];
    }
    let get = |keys: &[&str]| keys.iter().find_map(|k| meta.get(*k)).map(|v| clean(v)).filter(|v| !v.is_empty());
    let title = get(&["og:title", "twitter:title"]).or_else(|| {
        let at = find_tag(head, "title")?;
        let start = at + head[at..].find('>')? + 1;
        let end = start + head[start..].to_ascii_lowercase().find("</title")?;
        Some(clean(&head[start..end])).filter(|t| !t.is_empty())
    })?;
    let base = url::Url::parse(url).ok();
    let image = get(&["og:image", "og:image:url", "twitter:image"])
        .and_then(|src| base.as_ref()?.join(&src).ok())
        .map(String::from)
        .filter(|src| src.starts_with("https://"));
    Some(LinkPreview {
        url: url.to_string(),
        site: get(&["og:site_name"]).unwrap_or_else(|| host(url).trim_start_matches("www.").to_string()),
        title: cut(&title, 200),
        description: cut(&get(&["og:description", "twitter:description", "description"]).unwrap_or_default(), 400),
        image,
    })
}

/// Where the next `<name` tag starts (any case), from the `<`.
fn find_tag(html: &str, name: &str) -> Option<usize> {
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(&format!("<{name}")) {
        let at = from + at;
        let after = lower[at + 1 + name.len()..].chars().next();
        if after.is_none_or(|c| c.is_whitespace() || c == '>' || c == '/') {
            return Some(at);
        }
        from = at + 1;
    }
    None
}

/// An attribute's value in a tag, quoted either way or not at all.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name) {
        let at = from + at;
        from = at + name.len();
        let before = lower[..at].chars().next_back();
        if !before.is_some_and(char::is_whitespace) {
            continue;
        }
        let rest = tag[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let value = match rest.chars().next() {
            Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or(""),
            _ => rest.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or(""),
        };
        return Some(decode(value));
    }
    None
}

/// Text with its entities decoded and its whitespace made single spaces.
fn clean(s: &str) -> String {
    decode(s).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// At most `n` characters, with "…" if cut.
fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n - 1).collect::<String>().trim_end()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::text::from_html;

    #[test]
    fn reads_what_a_page_says_of_itself() {
        let html = r#"<html><head><title>Fallback</title>
            <meta property="og:title" content="Rust 2026 &amp; beyond">
            <meta name="description" content="  The plan
                for next year. ">
            <meta property='og:image' content='/img/card.png'/>
            </head><body><meta property="og:title" content="not this"></body></html>"#;
        let p = parse(html, "https://www.rust-lang.org/blog/x").unwrap();
        assert_eq!(p.title, "Rust 2026 & beyond");
        assert_eq!(p.description, "The plan for next year.");
        assert_eq!(p.image.as_deref(), Some("https://www.rust-lang.org/img/card.png"));
        assert_eq!(p.site, "rust-lang.org");
        let bare = parse("<head><TITLE>Just a title</TITLE></head>", "https://example.com").unwrap();
        assert_eq!((bare.title.as_str(), bare.image), ("Just a title", None));
        assert_eq!(parse("<head></head>", "https://example.com"), None);
    }

    #[test]
    fn picks_a_public_link() {
        let body = from_html(
            r#"<p>see <a href="https://teams.microsoft.com/l/x">this</a>, <code>https://x.dev</code> and <a href="https://github.com/a/b">the PR</a></p>"#,
        );
        assert_eq!(first_link(&body).as_deref(), Some("https://github.com/a/b"));
        assert_eq!(first_link(&from_html("<p>http://plain.example.com</p>")), None);
    }
}
