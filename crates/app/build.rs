use embed_resource::CompilationResult;

fn main() -> Result<(), CompilationResult> {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    embed_resource::compile("assets/app.rc", embed_resource::NONE).manifest_optional()
}
