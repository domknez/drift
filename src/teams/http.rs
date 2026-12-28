//! HTTP for the Teams services: one agent, the headers the web client sends, and
//! answers turned into JSON or a `backend::Error`.

use crate::backend::{Error, Result};
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;

/// The web client's user agent; some services answer other clients differently.
pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 Edg/126.0.0.0 Teams/24165.1410.2974.6689/49";
/// The largest answer read (the teams roster of a big tenant runs to megabytes).
const MAX_BODY: u64 = 32 << 20;

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .user_agent(USER_AGENT)
        .build()
        .into()
});

/// For uploads: a file of tens of megabytes can take minutes.
static SLOW_AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15 * 60)))
        .http_status_as_error(false)
        .user_agent(USER_AGENT)
        .build()
        .into()
});

pub enum Body<'a> {
    None,
    Json(&'a Value),
    Form(&'a [(&'a str, &'a str)]),
    /// A file's bytes, with their MIME type.
    Bytes(&'a [u8], &'a str),
}

#[derive(Clone, Copy)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// Send a request and read the answer as JSON (`Null` for an empty one).
pub fn request(method: Method, url: &str, headers: &[(&str, &str)], body: Body) -> Result<Value> {
    request_with(&AGENT, method, url, headers, body)
}

/// [`request`] with time for a big body to go up.
pub fn upload(method: Method, url: &str, headers: &[(&str, &str)], body: Body) -> Result<Value> {
    request_with(&SLOW_AGENT, method, url, headers, body)
}

fn request_with(agent: &ureq::Agent, method: Method, url: &str, headers: &[(&str, &str)], body: Body) -> Result<Value> {
    let path = url.split('?').next().unwrap_or(url);
    let verb = match method {
        Method::Get => "GET",
        Method::Post => "POST",
        Method::Put => "PUT",
        Method::Patch => "PATCH",
        Method::Delete => "DELETE",
    };
    log_debug!("{verb} {path}");
    let response = if matches!(method, Method::Get) {
        let mut req = agent.get(url);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        req.call()
    } else {
        let mut req = match method {
            Method::Put => agent.put(url),
            Method::Patch => agent.patch(url),
            Method::Delete => agent.delete(url).force_send_body(),
            _ => agent.post(url),
        };
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        match body {
            Body::None => req.send_empty(),
            Body::Json(v) => req.send_json(v),
            Body::Form(f) => req.send_form(f.iter().copied()),
            Body::Bytes(bytes, mime) => req.header("Content-Type", mime).send(bytes),
        }
    };
    let response = response.map_err(|e| Error::Network(e.to_string()))?;
    let status = response.status().as_u16();
    let text = response.into_body().with_config().limit(MAX_BODY).read_to_string().map_err(|e| Error::Network(e.to_string()))?;
    let json = if text.trim().is_empty() { Value::Null } else { serde_json::from_str(&text).unwrap_or(Value::Null) };
    match status {
        200..=299 => Ok(json),
        401 => {
            log_debug!("{path}: HTTP 401: {}", error_text(&json, &text));
            Err(Error::SignedOut)
        }
        _ => {
            log_warn!("{path}: HTTP {status}: {}", error_text(&json, &text));
            // The service's own code (`invalid_grant`, Graph's `ErrorAccessDenied`, …)
            // goes along.
            Err(Error::Service(match json["error"].as_str().or(json["error"]["code"].as_str()) {
                Some(code) => format!("HTTP {status} {code}"),
                None => format!("HTTP {status}"),
            }))
        }
    }
}

/// POST JSON that makes something, and the answer with where it was made (its
/// `Location`), which the chat service gives in place of a body.
pub fn create(url: &str, headers: &[(&str, &str)], body: &Value) -> Result<(Value, Option<String>)> {
    let path = url.split('?').next().unwrap_or(url);
    log_debug!("POST {path}");
    let mut req = AGENT.post(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let response = req.send_json(body).map_err(|e| Error::Network(e.to_string()))?;
    let status = response.status().as_u16();
    let location = response.headers().get("Location").and_then(|v| v.to_str().ok()).map(str::to_string);
    let text = response.into_body().with_config().limit(MAX_BODY).read_to_string().map_err(|e| Error::Network(e.to_string()))?;
    let json = if text.trim().is_empty() { Value::Null } else { serde_json::from_str(&text).unwrap_or(Value::Null) };
    match status {
        200..=299 => Ok((json, location)),
        401 => Err(Error::SignedOut),
        _ => {
            log_warn!("{path}: HTTP {status}: {}", error_text(&json, &text));
            Err(Error::Service(format!("HTTP {status}")))
        }
    }
}

/// GET a file (an image): its bytes.
pub fn fetch(url: &str, headers: &[(&str, &str)]) -> Result<Vec<u8>> {
    let mut req = AGENT.get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let response = req.call().map_err(|e| Error::Network(e.to_string()))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(if status == 401 { Error::SignedOut } else { Error::Service(format!("HTTP {status}")) });
    }
    response.into_body().with_config().limit(16 << 20).read_to_vec().map_err(|e| Error::Network(e.to_string()))
}

/// For pages anyone can read (a link's preview): no redirect followed blindly (each
/// is checked like the first address), a short wait, a browser's own user agent.
static PAGE_AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
        .build()
        .into()
});

/// The most of a page read for its preview (what's wanted is in its head).
const PAGE_MAX: u64 = 1 << 20;

/// A public web page's HTML (its first megabyte), and where it ended up after
/// redirects. Only https, and only on public addresses: a link in a message never
/// gets drift to knock on a machine of the user's own network.
pub fn page(url: &str) -> Result<(String, String)> {
    use std::io::Read;
    let mut url = url.to_string();
    for _ in 0..5 {
        if !public(&url) {
            return Err(Error::Service("not a public https address".into()));
        }
        let response =
            PAGE_AGENT.get(&url).header("Accept", "text/html,application/xhtml+xml").call().map_err(|e| Error::Network(e.to_string()))?;
        let status = response.status().as_u16();
        if (300..400).contains(&status) {
            let to = response.headers().get("location").and_then(|l| l.to_str().ok()).unwrap_or("");
            url = url::Url::parse(&url).and_then(|u| u.join(to)).map_err(|e| Error::Service(e.to_string()))?.into();
            continue;
        }
        if !(200..300).contains(&status) {
            return Err(Error::Service(format!("HTTP {status}")));
        }
        let html = response.headers().get("content-type").and_then(|t| t.to_str().ok()).is_none_or(|t| t.contains("html"));
        if !html {
            return Err(Error::Service("not a page".into()));
        }
        let mut bytes = Vec::new();
        response.into_body().into_reader().take(PAGE_MAX).read_to_end(&mut bytes).map_err(|e| Error::Network(e.to_string()))?;
        return Ok((String::from_utf8_lossy(&bytes).into_owned(), url));
    }
    Err(Error::Service("too many redirects".into()))
}

/// Whether `url` is https on a host whose every address is public (not this
/// machine, not a private or link-local network).
pub fn public(url: &str) -> bool {
    use std::net::{IpAddr, ToSocketAddrs};
    let Ok(parsed) = url::Url::parse(url) else { return false };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str() else { return false };
    let Ok(addresses) = (host.trim_start_matches('[').trim_end_matches(']'), parsed.port().unwrap_or(443)).to_socket_addrs() else {
        return false;
    };
    let addresses: Vec<IpAddr> = addresses.map(|a| a.ip()).collect();
    !addresses.is_empty()
        && addresses.iter().all(|ip| match ip {
            IpAddr::V4(v4) => {
                let [a, b, ..] = v4.octets();
                !(v4.is_private()
                    || v4.is_loopback()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.is_broadcast()
                    || v4.is_documentation()
                    || (a == 100 && (64..128).contains(&b)))
            }
            IpAddr::V6(v6) => {
                let first = v6.segments()[0];
                let mapped = v6.to_ipv4_mapped().is_some_and(|v4| v4.is_private() || v4.is_loopback() || v4.is_link_local());
                !(v6.is_loopback() || v6.is_unspecified() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80 || mapped)
            }
        })
}

/// GET a file of any size straight into `to` (written whole or not at all). A
/// refusal is the service's answer, not a sign-out: the file may just be out of reach.
pub fn download(url: &str, headers: &[(&str, &str)], to: &std::path::Path) -> Result<()> {
    let mut req = SLOW_AGENT.get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let response = req.call().map_err(|e| Error::Network(e.to_string()))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        log_warn!("download {}: HTTP {status}", url.split('?').next().unwrap_or(url));
        return Err(Error::Service(format!("HTTP {status}")));
    }
    let part = to.with_extension(match to.extension() {
        Some(ext) => format!("{}.part", ext.to_string_lossy()),
        None => "part".into(),
    });
    let written = (|| {
        let mut file = std::fs::File::create(&part)?;
        std::io::copy(&mut response.into_body().into_reader(), &mut file)?;
        file.sync_all()?;
        std::fs::rename(&part, to)
    })();
    written.map_err(|e| {
        let _ = std::fs::remove_file(&part);
        Error::Network(e.to_string())
    })
}

/// What an error answer says, short, for the log (never the whole body).
fn error_text(json: &Value, raw: &str) -> String {
    let said = ["error_description", "message", "errorCode", "error"].iter().find_map(|k| match &json[*k] {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) => o.get("message").and_then(Value::as_str).map(str::to_string),
        _ => None,
    });
    said.unwrap_or_else(|| raw.chars().take(200).collect()).lines().next().unwrap_or("").to_string()
}

/// `s` percent-encoded for a URL's query or path.
pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// The inverse of [`encode`] (`+` stays as it is).
pub fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_https_addresses() {
        assert!(!public("http://example.com"));
        assert!(!public("https://127.0.0.1/x"));
        assert!(!public("https://10.0.0.8"));
        assert!(!public("https://192.168.1.1"));
        assert!(!public("https://[::1]/"));
        assert!(!public("https://169.254.169.254/latest"));
        assert!(public("https://93.184.215.14/"));
    }

    #[test]
    fn encodes_and_decodes() {
        assert_eq!(encode("19:a b@thread.v2"), "19%3Aa%20b%40thread.v2");
        assert_eq!(decode(&encode("x/y?z=1&ä")), "x/y?z=1&ä");
        assert_eq!(decode("100%"), "100%");
    }
}
