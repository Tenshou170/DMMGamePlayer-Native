// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(exit_code) = dmmgp_native_lib::run_cli(&args) {
        std::process::exit(exit_code);
    }

    #[cfg(target_os = "linux")]
    {
        // On Wayland with NVIDIA proprietary drivers, WebKitGTK's DMABUF renderer can fail with
        // GBM buffer errors or render a blank window unless disabled.
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
            && std::env::var_os("WAYLAND_DISPLAY").is_some()
            && std::path::Path::new("/proc/driver/nvidia/version").exists()
        {
            // SAFETY: called at the very start of main() before any threads are spawned.
            unsafe {
                std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
            }
        }
    }

    dmmgp_native_lib::run()
}
