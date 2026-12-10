use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // steamworks-sys links the Steam API as a load-time import, so the library
    // must ship next to the executable. Generate libs/<lib> (bundled via
    // tauri.windows.conf.json / tauri.macos.conf.json) from the steamworks-sys
    // build output so it always matches the version pinned in Cargo.lock. Runs
    // before tauri_build::build(), which validates the bundled files.
    let target = env::var("TARGET").unwrap_or_default();
    let lib_name = if target.contains("windows") {
        Some("steam_api64.dll")
    } else if target.contains("apple-darwin") {
        Some("libsteam_api.dylib")
    } else {
        None
    };
    if let Some(lib_name) = lib_name {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let build_dir = out_dir
            .ancestors()
            .find(|p| p.file_name().is_some_and(|n| n == "build"))
            .unwrap();
        let mut lib = None;
        if let Ok(entries) = fs::read_dir(build_dir) {
            'outer: for e in entries.flatten() {
                if !e
                    .file_name()
                    .to_string_lossy()
                    .starts_with("steamworks-sys")
                {
                    continue;
                }
                let p = e.path();
                if p.join("out").join(lib_name).exists() {
                    lib = Some(p.join("out").join(lib_name));
                    break 'outer;
                }
                // cargo also uses build/steamworks-sys/<hash>/out
                if let Ok(sub) = fs::read_dir(&p) {
                    for s in sub.flatten() {
                        let c = s.path().join("out").join(lib_name);
                        if c.exists() {
                            lib = Some(c);
                            break 'outer;
                        }
                    }
                }
            }
        }
        if let Some(lib) = lib {
            let libs = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("libs");
            fs::create_dir_all(&libs).ok();
            fs::copy(&lib, libs.join(lib_name)).ok();
        } else {
            println!("cargo:warning={lib_name} not found in steamworks-sys build output");
        }
    }
    tauri_build::build();
}
