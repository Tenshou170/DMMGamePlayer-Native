// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(exit_code) = dmmgp_native_lib::run_cli(&args) {
        std::process::exit(exit_code);
    }

    #[cfg(target_os = "linux")]
    {
        raise_file_descriptor_limit();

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

#[cfg(target_os = "linux")]
fn raise_file_descriptor_limit() {
    const TARGET_LIMIT: libc::rlim_t = 65_536;

    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` points to a valid, writable `rlimit`.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        eprintln!(
            "Could not read the open-file limit: {}",
            std::io::Error::last_os_error()
        );
        return;
    }

    let target = TARGET_LIMIT.min(limit.rlim_max);
    if limit.rlim_cur >= target {
        return;
    }

    limit.rlim_cur = target;
    // SAFETY: `limit` contains the current hard limit and a soft limit no greater than it.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
        eprintln!(
            "Could not raise the open-file limit to {target}: {}",
            std::io::Error::last_os_error()
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn raises_soft_file_descriptor_limit_for_webkit() {
        let mut before = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `before` points to a valid, writable `rlimit`.
        assert_eq!(
            unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut before) },
            0
        );

        super::raise_file_descriptor_limit();

        let mut after = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `after` points to a valid, writable `rlimit`.
        assert_eq!(
            unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut after) },
            0
        );

        assert_eq!(after.rlim_max, before.rlim_max);
        assert!(after.rlim_cur >= before.rlim_cur.max(65_536.min(before.rlim_max)));
    }
}
