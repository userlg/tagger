//! Embeds assets/tagger.ico into tagger.exe so Explorer and the taskbar show it.
//! Regenerate the icon with `cargo run --example make_icon`.

fn main() {
    println!("cargo:rerun-if-changed=assets/tagger.rc");
    println!("cargo:rerun-if-changed=assets/tagger.ico");

    // The icon is cosmetic: if no resource compiler is found the build still succeeds.
    embed_resource::compile("assets/tagger.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
