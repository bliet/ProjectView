//! Turns a project document (README, CLAUDE.md) into safe HTML.

use domain::{Document, DocumentFormat};
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};
use std::borrow::Cow;

/// Prefix of rewritten links to files inside the project. The document
/// pane intercepts clicks on them and opens the file with its default
/// application.
pub const LOCAL_LINK_PREFIX: &str = "#local:";
/// Prefix of the `id` of every heading, so document anchors cannot clash
/// with ids of the app.
pub const HEADING_ID_PREFIX: &str = "readme-";

/// The document as HTML. Markdown is rendered with the GitHub extensions;
/// plain text is shown preformatted. The result is sanitized: scripts,
/// event handlers and other active content are removed.
///
/// Images with a relative path are loaded from `asset_base` (e.g.
/// `/readme-file/3`) followed by the path; relative links to files become
/// [`LOCAL_LINK_PREFIX`] links.
pub fn render_document(document: &Document, asset_base: &str) -> String {
    let html = match document.format {
        DocumentFormat::Markdown => markdown_to_html(&document.content),
        DocumentFormat::PlainText => format!(
            "<pre class=\"plain-readme\">{}</pre>",
            escape_html(&document.content)
        ),
    };
    sanitize(&html, asset_base)
}

fn markdown_to_html(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_GFM;
    let events = with_heading_ids(Parser::new_ext(markdown, options).collect());
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, events.into_iter());
    out
}

/// Gives every heading without an explicit id a GitHub-style id, so links
/// like `[Usage](#usage)` work.
fn with_heading_ids(mut events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut used: Vec<String> = Vec::new();
    let mut index = 0;
    while index < events.len() {
        if let Event::Start(Tag::Heading { id: None, .. }) = &events[index] {
            let text: String = events[index + 1..]
                .iter()
                .take_while(|event| !matches!(event, Event::End(TagEnd::Heading(_))))
                .filter_map(|event| match event {
                    Event::Text(text) | Event::Code(text) => Some(text.as_ref()),
                    _ => None,
                })
                .collect();
            let slug = unique_slug(&slugify(&text), &mut used);
            if let Event::Start(Tag::Heading { id, .. }) = &mut events[index] {
                *id = Some(CowStr::from(format!("{HEADING_ID_PREFIX}{slug}")));
            }
        }
        index += 1;
    }
    events
}

/// GitHub's anchor for a heading: lower case, spaces become dashes, and
/// punctuation other than `-` and `_` is dropped.
pub fn slugify(text: &str) -> String {
    text.trim()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                Some(c.to_lowercase().collect::<String>())
            } else if c.is_whitespace() {
                Some("-".to_owned())
            } else {
                None
            }
        })
        .collect()
}

fn unique_slug(slug: &str, used: &mut Vec<String>) -> String {
    let mut candidate = slug.to_owned();
    let mut n = 1;
    while used.contains(&candidate) {
        candidate = format!("{slug}-{n}");
        n += 1;
    }
    used.push(candidate.clone());
    candidate
}

fn sanitize(html: &str, asset_base: &str) -> String {
    let base = asset_base.trim_end_matches('/').to_owned();
    ammonia::Builder::default()
        .add_tags(["input"])
        .add_tag_attributes("input", ["type", "checked", "disabled"])
        .add_tag_attributes("p", ["align"])
        .add_tag_attributes("div", ["align"])
        .add_tag_attributes("img", ["align"])
        .add_tag_attributes("h1", ["align"])
        .add_tag_attributes("h2", ["align"])
        .add_tag_attributes("h3", ["align"])
        .add_generic_attributes(["id"])
        .add_allowed_classes("pre", ["plain-readme"])
        .add_allowed_classes(
            "blockquote",
            [
                "markdown-alert-note",
                "markdown-alert-tip",
                "markdown-alert-important",
                "markdown-alert-warning",
                "markdown-alert-caution",
            ],
        )
        .attribute_filter(move |element, attribute, value| {
            rewrite_attribute(element, attribute, value, &base)
        })
        .clean(html)
        .to_string()
}

fn rewrite_attribute<'u>(
    element: &str,
    attribute: &str,
    value: &'u str,
    base: &str,
) -> Option<Cow<'u, str>> {
    match (element, attribute) {
        ("input", "type") => (value == "checkbox").then_some(Cow::Borrowed(value)),
        ("img", "src") => Some(match project_relative(value) {
            Some(path) => Cow::Owned(format!("{base}/{}", encode_path(&path))),
            None => Cow::Borrowed(value),
        }),
        ("a", "href") => Some(match value.strip_prefix('#') {
            Some(anchor) => Cow::Owned(format!("#{HEADING_ID_PREFIX}{anchor}")),
            None => match project_relative(value) {
                Some(path) => Cow::Owned(format!("{LOCAL_LINK_PREFIX}{path}")),
                None => Cow::Borrowed(value),
            },
        }),
        _ => Some(Cow::Borrowed(value)),
    }
}

/// The decoded path of a URL that points to a file inside the project, or
/// `None` for absolute URLs (`https:`, `mailto:`, `data:` …), anchors and
/// absolute paths. Query and fragment are dropped.
pub fn project_relative(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty() || url.starts_with(['#', '/', '\\']) || has_scheme(url) {
        return None;
    }
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let path = percent_decode(path.strip_prefix("./").unwrap_or(path));
    (!path.is_empty()).then_some(path)
}

fn has_scheme(url: &str) -> bool {
    match url.split_once(':') {
        Some((scheme, _)) => {
            !scheme.is_empty()
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        }
        None => false,
    }
}

/// Percent-encodes a path for a URL, keeping `/` as separator.
pub fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Decodes `%XX` sequences. Invalid sequences stay as they are, and bytes
/// that are not UTF-8 are replaced.
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = bytes
                .get(i + 1..i + 3)
                .and_then(|hex| std::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}
