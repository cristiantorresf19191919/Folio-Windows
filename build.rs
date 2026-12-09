use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("out dir"));
    let icon = root
        .join("assets/app.ico")
        .to_string_lossy()
        .replace('\\', "/");
    let rc = out.join("app-icon.rc");
    let res = out.join("app-icon.res");
    std::fs::write(&rc, format!("1 ICON \"{icon}\"\n")).expect("write icon resource");
    let mut candidates = vec![PathBuf::from("rc.exe")];
    for base in [
        env::var_os("WindowsSdkDir").map(PathBuf::from),
        env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Windows Kits/10")),
    ]
    .into_iter()
    .flatten()
    {
        let bin = base.join("bin");
        candidates.push(bin.join("x64/rc.exe"));
        if let Ok(entries) = std::fs::read_dir(bin) {
            let mut dirs: Vec<_> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            dirs.sort();
            for d in dirs.into_iter().rev() {
                candidates.push(d.join("x64/rc.exe"));
            }
        }
    }
    let mut compiled = false;
    for compiler in candidates {
        match Command::new(compiler)
            .arg("/nologo")
            .arg("/fo")
            .arg(&res)
            .arg(&rc)
            .output()
        {
            Ok(result) if result.status.success() => {
                compiled = true;
                break;
            }
            _ => {}
        }
    }
    assert!(
        compiled,
        "A Windows SDK resource compiler is required to embed the app icon"
    );
    println!("cargo:rustc-link-arg-bins={}", res.display());
}
