fn main() {
    println!("cargo:rerun-if-changed=src/ocr/vision.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("src/ocr/vision.m")
            .flag("-fobjc-arc")
            .compile("mochi_vision");
        for framework in ["Foundation", "Vision", "CoreGraphics", "ImageIO"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        println!("cargo:rustc-link-lib=objc");
    }
}
