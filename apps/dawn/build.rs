fn main() {
    println!("cargo:rerun-if-changed=assets/dawn.ico");
    println!("cargo:rerun-if-changed=assets/dawn.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // GPUI's Windows backend loads the application icon from resource ID 1.
        embed_resource::compile("assets/dawn.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("failed to embed DAWN application icon");
    }
}
