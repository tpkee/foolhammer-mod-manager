use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // steamworks-sys links steam_api64 as a load-time import, so steam_api64.dll
    // must ship next to the exe. Generate libs/steam_api64.dll (bundled via
    // tauri.windows.conf.json) from the steamworks-sys build output so it always
    // matches the version pinned in Cargo.lock. Runs before tauri_build::build(),
    // which validates bundle.resources.
    if env::var("TARGET").is_ok_and(|t| t.contains("windows")) {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let build_dir = out_dir
            .ancestors()
            .find(|p| p.file_name().is_some_and(|n| n == "build"))
            .unwrap();
        let mut dll = None;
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
                if p.join("out/steam_api64.dll").exists() {
                    dll = Some(p.join("out/steam_api64.dll"));
                    break 'outer;
                }
                // cargo also uses build/steamworks-sys/<hash>/out
                if let Ok(sub) = fs::read_dir(&p) {
                    for s in sub.flatten() {
                        let c = s.path().join("out/steam_api64.dll");
                        if c.exists() {
                            dll = Some(c);
                            break 'outer;
                        }
                    }
                }
            }
        }
        if let Some(dll) = dll {
            let libs = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("libs");
            fs::create_dir_all(&libs).ok();
            fs::copy(&dll, libs.join("steam_api64.dll")).ok();
        } else {
            println!("cargo:warning=steam_api64.dll not found in steamworks-sys build output");
        }
    }
    tauri_build::build();
}
