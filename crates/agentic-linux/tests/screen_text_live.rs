use agentic_linux::desktop::{ScreenView, capture_screen, screen_report};
use agentic_linux::ocr::{png_size, recognize};

#[tokio::test]
#[ignore = "captures the live screen through the GNOME screenshot portal; run with --ignored"]
async fn screen_text_reads_the_live_screen() {
    let dir = tempfile::tempdir().unwrap();
    let shot = capture_screen(&dir.path().join("screen.png"))
        .await
        .expect("screenshot");
    let image_size = png_size(&std::fs::read(&shot).unwrap()).expect("png");
    let lines = recognize(&shot).expect("ocr");
    let view = ScreenView {
        image_size,
        area: None,
        cursor: None,
    };
    let report = screen_report(&view, &lines);
    println!("{}", report.chars().take(600).collect::<String>());
    assert!(lines.len() > 3, "too little text on screen");
}
