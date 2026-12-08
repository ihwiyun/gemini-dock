fn main() {
    #[cfg(windows)]
    embed_windows_icon();
}

#[cfg(windows)]
fn embed_windows_icon() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=icons/icon.ico");

    let mut res = winresource::WindowsResource::new();
    res.set_icon("icons/icon.ico");
    res.set("ProductName", "gemini-dock");
    res.set(
        "FileDescription",
        "Lightweight pure-Rust AI sidebar for Gemini CLI, Antigravity & Local LLMs",
    );
    res.set("LegalCopyright", "GPL-3.0-only");

    if let Err(err) = res.compile() {
        panic!("failed to compile Windows icon resource: {err}");
    }
}
