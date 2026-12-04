fn main() {
    println!("cargo:rerun-if-changed=assets/SwiftTray.ico");
    println!("cargo:rerun-if-changed=assets/SwiftTray-tray.ico");
    println!("cargo:rerun-if-changed=assets/tray-outline-white.ico");
    println!("cargo:rerun-if-changed=assets/tray-outline-black.ico");
    println!("cargo:rerun-if-changed=assets/tray-solid-white.ico");
    println!("cargo:rerun-if-changed=assets/tray-solid-black.ico");
    println!("cargo:rerun-if-changed=assets/tray-waveform-white.ico");
    println!("cargo:rerun-if-changed=assets/tray-waveform-black.ico");
    for extra in ["tray-color-dark-taskbar.ico","tray-color-light-taskbar.ico"] {
        println!("cargo:rerun-if-changed=assets/{extra}");
    }
    if cfg!(target_os = "windows") {
        let mut resource = winres::WindowsResource::new();
        resource
            .set_icon("assets/SwiftTray.ico")
            // ID 1 stays the default Windows application icon.
            // ID 2 is loaded explicitly by the notification area only.
            .set_icon_with_id("assets/SwiftTray-tray.ico", "2")
            .set_icon_with_id("assets/tray-outline-white.ico", "3")
            .set_icon_with_id("assets/tray-outline-black.ico", "4")
            .set_icon_with_id("assets/tray-waveform-white.ico", "5")
            .set_icon_with_id("assets/tray-waveform-black.ico", "6")
            .set_icon_with_id("assets/tray-color-dark-taskbar.ico", "7")
            .set_icon_with_id("assets/tray-color-light-taskbar.ico", "8")
            .set_icon_with_id("assets/tray-solid-white.ico", "9")
            .set_icon_with_id("assets/tray-solid-black.ico", "10")
            .set("FileDescription", "SwiftTray")
            .set("ProductName", "SwiftTray")
            .set("FileVersion", env!("CARGO_PKG_VERSION"))
            .set("ProductVersion", env!("CARGO_PKG_VERSION"))
            .set("OriginalFilename", "SwiftTray.exe")
            .set("InternalName", "SwiftTray.exe");
        resource.compile().expect("Windows resource compilation failed");
    }
}
