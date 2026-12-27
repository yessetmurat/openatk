//! Links the program's icon, which GPUI takes for the window and the tray for its own.

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/app.rc");
        println!("cargo:rerun-if-changed=assets/app.ico");

        embed_resource::compile("assets/app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("the resource compiler of the Windows SDK links the icon");
    }
}
