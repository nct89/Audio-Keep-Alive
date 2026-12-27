//! Build script: embed the application icon into the Windows executable.
//!
//! GPUI's Windows platform loads icon resource ID 1 when it registers its
//! window class, so the same resource drives the taskbar/Alt-Tab icon and the
//! icon shown by Explorer (including the desktop shortcut).

fn main() {
    println!("cargo:rerun-if-changed=assets/audio-keep-alive.rc");
    println!("cargo:rerun-if-changed=assets/audio-keep-alive.ico");

    #[cfg(target_os = "windows")]
    {
        embed_resource::compile(
            "assets/audio-keep-alive.rc",
            embed_resource::ParamsIncludeDirs(&["assets"]),
        )
        .manifest_optional()
        .expect("compile Windows icon resource");
    }
}
