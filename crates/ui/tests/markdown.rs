use domain::Document;
use ui::view::markdown::{encode_path, percent_decode, project_relative, render_document, slugify};

fn render(markdown: &str) -> String {
    render_document(&Document::new("README.md", markdown), "/readme-file/7")
}

#[test]
fn renders_github_markdown() {
    let html = render("# Title\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n- [x] done\n\n~~old~~");
    assert!(
        html.contains("<h1 id=\"readme-title\">Title</h1>"),
        "{html}"
    );
    assert!(html.contains("<table>"), "{html}");
    assert!(html.contains("type=\"checkbox\""), "{html}");
    assert!(html.contains("<del>old</del>"), "{html}");
}

#[test]
fn removes_scripts_and_event_handlers() {
    let html = render(
        "<script>alert(1)</script>\n\n<img src=\"x.png\" onerror=\"alert(2)\">\n\n<a href=\"javascript:alert(3)\">x</a>",
    );
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("onerror"), "{html}");
    assert!(!html.contains("javascript:"), "{html}");
}

#[test]
fn only_checkbox_inputs_survive() {
    let html = render("<input type=\"text\" value=\"x\">");
    assert!(!html.contains("type=\"text\""), "{html}");
}

#[test]
fn relative_images_load_from_the_project() {
    let html = render(
        "![shot](docs/screen%20shot.png) ![badge](https://img.shields.io/x.svg)\n\n<img src=\"./logo.svg\" width=\"80\">",
    );
    assert!(
        html.contains("src=\"/readme-file/7/docs/screen%20shot.png\""),
        "{html}"
    );
    assert!(
        html.contains("src=\"https://img.shields.io/x.svg\""),
        "{html}"
    );
    assert!(html.contains("src=\"/readme-file/7/logo.svg\""), "{html}");
    assert!(html.contains("width=\"80\""), "{html}");
}

#[test]
fn links_are_rewritten_by_kind() {
    let html =
        render("[road](ROADMAP.md) [web](https://example.com) [up](#usage) [mail](mailto:a@b.c)");
    assert!(html.contains("href=\"#local:ROADMAP.md\""), "{html}");
    assert!(html.contains("href=\"https://example.com\""), "{html}");
    assert!(html.contains("href=\"#readme-usage\""), "{html}");
    assert!(html.contains("href=\"mailto:a@b.c\""), "{html}");
}

#[test]
fn duplicate_headings_get_numbered_ids() {
    let html = render("## Setup\n\n## Setup");
    assert!(html.contains("id=\"readme-setup\""), "{html}");
    assert!(html.contains("id=\"readme-setup-1\""), "{html}");
}

#[test]
fn plain_text_is_escaped() {
    let html = render_document(&Document::new("README", "a <b> & c"), "/x");
    assert!(
        html.contains("<pre class=\"plain-readme\">a &lt;b&gt; &amp; c</pre>"),
        "{html}"
    );
}

#[test]
fn slugs_follow_github() {
    assert_eq!(slugify("Getting Started!"), "getting-started");
    assert_eq!(slugify("API `v2` – Übersicht"), "api-v2--übersicht");
}

#[test]
fn project_relative_urls() {
    assert_eq!(
        project_relative("docs/a.png").as_deref(),
        Some("docs/a.png")
    );
    assert_eq!(
        project_relative("./a%20b.png?raw=1").as_deref(),
        Some("a b.png")
    );
    assert_eq!(project_relative("https://x.org/a.png"), None);
    assert_eq!(project_relative("data:image/png;base64,AA"), None);
    assert_eq!(project_relative("/abs.png"), None);
    assert_eq!(project_relative("#top"), None);
    assert_eq!(project_relative(""), None);
}

#[test]
fn encoding_round_trips() {
    let path = "docs/Bild mit Ü & #.png";
    assert_eq!(percent_decode(&encode_path(path)), path);
    assert_eq!(percent_decode("100%"), "100%");
}

#[test]
fn github_alerts_keep_their_class() {
    let html = render("> [!WARNING]\n> Careful.");
    assert!(
        html.contains("<blockquote class=\"markdown-alert-warning\">"),
        "{html}"
    );
}
