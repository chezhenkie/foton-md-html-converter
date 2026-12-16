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
    let mut res = winresource::WindowsResource::new();
    res.set("FileDescription", "Markdown to styled HTML converter");
    res.set("ProductName", &format!("foton-md-html-converter-{arch}"));
    res.set("CompanyName", "westercoder");
    res.set("FileVersion", "1.10.0.0");
    res.set("ProductVersion", "1.10.0.0");
    res.set("LegalCopyright", "Copyright 2026 westercoder");
    res.set(
        "OriginalFilename",
        &format!("foton-md-html-converter-{arch}.exe"),
    );
    res.set_icon("icon.ico");
    res.set_language(0x0409);
    res.compile().expect("Failed to compile Windows resources");
}
