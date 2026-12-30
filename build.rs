use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/aume.ico");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let rc = out.join("aume.rc");
    let obj = out.join("aume.o");
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets/aume.ico");
    let icon_path = icon.to_string_lossy().replace('\\', "/");
    std::fs::write(&rc, format!("1 ICON \"{}\"\n", icon_path)).unwrap();
    let status = Command::new("windres").args(["--preprocessor=aume-rcpp.exe", "-i"]).arg(&rc).args(["-o"]).arg(&obj).args(["-O", "coff"]).status().expect("需要 GNU windres，确保它在 PATH 中");
    assert!(status.success(), "无法编译应用图标");
    println!("cargo:rustc-link-arg={}", obj.display());
    let def = out.join("dwmapi.def");
    std::fs::write(&def, "LIBRARY dwmapi.dll\nEXPORTS\n    DwmGetWindowAttribute\n").unwrap();
    let lib = out.join("libdwmapi.a");
    let status = Command::new("dlltool").args(["-m", "i386:x86-64", "-d"]).arg(&def).arg("-l").arg(&lib).status().expect("需要 GNU dlltool");
    assert!(status.success(), "无法生成 dwmapi 导入库");
    println!("cargo:rustc-link-search=native={}", out.display());
}


