use std::{env, fs, path::PathBuf, process::Command};

fn windows_rc() -> PathBuf {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return PathBuf::from("rc.exe");
    }
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let mut versions: Vec<_> = fs::read_dir(kits)
        .expect("Windows SDK resource compiler not found")
        .filter_map(Result::ok)
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    versions.sort();
    versions.pop().expect("Windows SDK resource compiler not found")
}

fn main() {
    println!("cargo:rerun-if-changed=src/favicon.ico");
    println!("cargo:rerun-if-changed=icon.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource = out.join(if msvc { "homedroid-icon.res" } else { "homedroid-icon.o" });
    let status = if msvc {
        Command::new(windows_rc())
            .args(["/nologo", &format!("/fo{}", resource.display()), "icon.rc"])
            .status()
    } else {
        Command::new("windres")
            .args(["icon.rc", "-O", "coff", "-o"])
            .arg(&resource)
            .status()
    };
    assert!(status.is_ok_and(|s| s.success()), "Windows icon resource compilation failed");
    println!("cargo:rustc-link-arg={}", resource.display());
}
