use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::vector::{
    MAX_SVG_BYTES, NOT_SVG, SVG_TOO_LARGE, detect_vector_clis_in, doctor_report, optimize_svg,
};
use tempfile::TempDir;

const EXECUTABLE: u32 = 0o755;
const SAMPLE_SVG: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">
<!-- Generator: some editor -->
<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" width="10" height="10" sodipodi:docname="drawing.svg" data-name="Layer 1">
  <metadata>editor metadata</metadata>
  <title></title>
  <titlebar-note>keep</titlebar-note>
  <title>Logo</title>
  <rect x="0" y="0" width="10" height="10" inkscape:label="rect" fill="#ff0000"/>
  <text x="1" y="9">  Hello  world  </text>
  <style>.a { fill: red; } <!-- kept --></style>
</svg>
"##;

#[test]
fn optimizer_strips_editor_bloat_and_keeps_meaningful_content() {
    let out = optimize_svg(SAMPLE_SVG).unwrap();
    assert!(out.optimized_bytes < out.original_bytes);
    assert_eq!(out.optimized_bytes, out.svg.len());
    for gone in [
        "<?xml",
        "<!DOCTYPE",
        "<!-- Generator",
        "<metadata",
        "<title></title>",
        "inkscape",
        "sodipodi",
        "data-name",
    ] {
        assert!(!out.svg.contains(gone), "left over {gone:?} in {}", out.svg);
    }
    for kept in [
        "<svg",
        "</svg>",
        "width=\"10\"",
        "fill=\"#ff0000\"",
        "  Hello  world  ",
        ".a { fill: red; } <!-- kept -->",
        "<title>Logo</title>",
        "<titlebar-note>keep</titlebar-note>",
    ] {
        assert!(out.svg.contains(kept), "missing {kept:?} in {}", out.svg);
    }
    assert!(
        out.svg
            .trim_start()
            .starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">"),
        "{}",
        out.svg
    );
}

#[test]
fn optimizer_rejects_non_svg_and_oversized_input() {
    assert_eq!(
        optimize_svg("<html><body>nope</body></html>").unwrap_err(),
        NOT_SVG
    );
    assert_eq!(optimize_svg("plain text").unwrap_err(), NOT_SVG);
    let huge = format!("<svg>{}</svg>", "x".repeat(MAX_SVG_BYTES));
    assert_eq!(optimize_svg(&huge).unwrap_err(), SVG_TOO_LARGE);
}

#[test]
fn external_clis_are_reported_only_when_detected() {
    let dir = TempDir::new().unwrap();
    let svgo = dir.path().join("svgo");
    fs::write(&svgo, "#!/bin/sh\n").unwrap();
    fs::set_permissions(&svgo, fs::Permissions::from_mode(EXECUTABLE)).unwrap();
    let detected = detect_vector_clis_in(&[dir.path().to_path_buf()]);
    assert_eq!(detected, vec![("svgo", svgo.clone())]);
    let report = doctor_report(&detected);
    assert!(report.starts_with("[vector-tools] builtin=ready (zero-dependency SVG optimizer); "));
    assert!(report.contains(&format!(
        "svgo={}; potrace=not found; inkscape=not found;",
        svgo.display()
    )));
    let none = doctor_report(&detect_vector_clis_in(&[]));
    assert!(none.contains("svgo=not found; potrace=not found; inkscape=not found;"));
}
