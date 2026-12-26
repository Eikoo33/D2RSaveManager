//! Embeds the resources of `resources.rc` (the icon of the application) in the executable.

fn main() {
    // the resources only: without these lines, any file of the crate would run the script again
    println!("cargo::rerun-if-changed=resources.rc");
    println!("cargo::rerun-if-changed=../d2r-server/icons/d2r-save-manager.ico");
    embed_resource::compile("resources.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("the resources of the executable");
}
