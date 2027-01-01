use std::{env, path::Path, process::Command};
// Puts the icon, version info and manifest into the exe, using whichever resource compiler is around.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let app = if env::var("CARGO_FEATURE_NOTHING").is_ok() { "nothing" } else { "something" }; let rc = format!("res/{app}/app.rc");
    let out = env::var("OUT_DIR").unwrap();
    if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "gnu" {
        let o = Path::new(&out).join("app.o");
        let tool = if cfg!(windows) { "windres" } else { "x86_64-w64-mingw32-windres" };
        let ok = Command::new(tool).args(["-I", "res", "-i", &rc, "-o"]).arg(&o).status().map(|s| s.success()).unwrap_or(false);
        assert!(ok, "windres failed");
        println!("cargo:rustc-link-arg-bins={}", o.display());
    } else {
        let o = Path::new(&out).join("app.res");
        if Command::new("rc").args(["/nologo", "/i", "res", "/fo"]).arg(&o).arg(&rc).status().map(|s| s.success()).unwrap_or(false) {
            println!("cargo:rustc-link-arg-bins={}", o.display());
            println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
        } else { println!("cargo:warning=rc.exe not found, building without an icon"); }
    }
}
