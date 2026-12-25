fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let resources = std::path::Path::new("windows");
    let rc = resources.join("aether.rc");
    println!("cargo:rerun-if-changed={}", rc.display());
    println!("cargo:rerun-if-changed=windows/aether.ico");
    embed_resource::compile_for(
        rc,
        ["aether-gpui"],
        embed_resource::ParamsIncludeDirs([resources]),
    )
    .manifest_required()
    .expect("Cannot embed the Aether Windows application icon");
}
