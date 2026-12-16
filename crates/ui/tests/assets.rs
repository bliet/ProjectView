use ui::view::assets::{asset_base, mime_type, requested_file};

#[test]
fn requests_map_to_project_files() {
    assert_eq!(asset_base(3), "/readme-file/3");
    assert_eq!(
        requested_file("/readme-file/3/docs/screen%20shot.png").as_deref(),
        Some("docs/screen shot.png")
    );
    assert_eq!(requested_file("/readme-file/3/"), None);
    assert_eq!(requested_file("/other/3/a.png"), None);
}

#[test]
fn mime_types_by_extension() {
    assert_eq!(mime_type("a/b.PNG"), "image/png");
    assert_eq!(mime_type("logo.svg"), "image/svg+xml");
    assert_eq!(mime_type("noext"), "application/octet-stream");
}
