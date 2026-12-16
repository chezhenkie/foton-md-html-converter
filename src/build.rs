fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }

    let arch = if target.contains("aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let version = format!("{}.0", env!("CARGO_PKG_VERSION"));
    let mut res = winresource::WindowsResource::new();
    res.set("FileDescription", "Markdown to styled HTML converter");
    res.set("ProductName", &format!("foton-md-html-converter-{arch}"));
    res.set("CompanyName", "westercoder");
    res.set("FileVersion", &version);
    res.set("ProductVersion", &version);
    res.set("LegalCopyright", "Copyright 2026 westercoder");
    res.set(
        "OriginalFilename",
        &format!("foton-md-html-converter-{arch}.exe"),
    );
    res.set_icon("icon.ico");
    res.set_language(0x0409);
    res.compile().expect("Failed to compile Windows resources");
}
