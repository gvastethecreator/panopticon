fn main() {
    // Increase the main-thread stack from the 1 MB Windows default to 8 MB so
    // that Slint's recursive layout solver can handle large conditional element
    // trees (e.g. the Theme & Background settings page) without hitting
    // STATUS_STACK_OVERFLOW (0xc00000fd).
    #[cfg(target_os = "windows")]
    println!("cargo:rustc-link-arg=/STACK:8388608");

    // `option_env!` in the binary controls whether package updates are handled
    // by Microsoft Store or by the direct GitHub release channel. Make this
    // input explicit so switching channels always invalidates Cargo's build
    // fingerprint and cannot reuse the wrong executable.
    println!("cargo:rerun-if-env-changed=PANOPTICON_DISTRIBUTION_CHANNEL");
    // Keep in step with `app::distribution`: Store builds must not even link the
    // GitHub release checker.
    println!("cargo:rustc-check-cfg=cfg(store_channel)");
    if std::env::var("PANOPTICON_DISTRIBUTION_CHANNEL").is_ok_and(|channel| {
        channel.eq_ignore_ascii_case("store") || channel.eq_ignore_ascii_case("microsoft-store")
    }) {
        println!("cargo:rustc-cfg=store_channel");
    }

    println!("cargo:rerun-if-changed=ui/main.slint");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/ui-icons");
    for font_path in [
        "assets/fonts/MirandaSans-Regular.ttf",
        "assets/fonts/MirandaSans-Medium.ttf",
        "assets/fonts/MirandaSans-SemiBold.ttf",
        "assets/fonts/MirandaSans-Bold.ttf",
        "assets/fonts/MirandaSans-Italic.ttf",
        "assets/fonts/MirandaSans-MediumItalic.ttf",
        "assets/fonts/MirandaSans-SemiBoldItalic.ttf",
        "assets/fonts/MirandaSans-BoldItalic.ttf",
    ] {
        println!("cargo:rerun-if-changed={font_path}");
    }

    // Edition 1.18 keeps pre-1.19 `if` / `for` layout. Edition 1.19 changes parent sizing.
    let config = slint_build::CompilerConfiguration::new()
        .with_style("cosmic".to_owned())
        .with_edition((1, 18));
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint UI compilation failed");

    // Embed the application icon and version metadata into the Windows
    // executable so that Explorer, the taskbar, and Alt-Tab show the correct icon.
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    if let Err(e) = res.compile() {
        // Non-fatal: print a cargo warning and continue.
        println!("cargo:warning=icon embedding failed: {e}");
    }
}
