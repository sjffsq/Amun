use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/aume.ico");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let rc = out.join("aume.rc");
    let obj = out.join("aume.o");
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets/aume.ico");
    let icon_path = icon.to_string_lossy().replace('\\', "/");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let parts: Vec<u16> = version.split('.').map(|part| part.parse().expect("Invalid application version")).collect();
    assert_eq!(parts.len(), 3, "The application version must contain three components");
    let resource_version = format!("{},{},{},0", parts[0], parts[1], parts[2]);
    std::fs::write(&rc, format!(r#"1 ICON "{icon_path}"
1 VERSIONINFO
FILEVERSION {resource_version}
PRODUCTVERSION {resource_version}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "FileDescription", "Aume\0"
            VALUE "FileVersion", "{version}\0"
            VALUE "InternalName", "aume\0"
            VALUE "OriginalFilename", "Aume.exe\0"
            VALUE "ProductName", "Aume\0"
            VALUE "ProductVersion", "{version}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#)).unwrap();
    let status = Command::new("windres").args(["--preprocessor=aume-rcpp.exe", "-i"]).arg(&rc).args(["-o"]).arg(&obj).args(["-O", "coff"]).status().expect("GNU windres must be available in PATH");
    assert!(status.success(), "Failed to compile the application icon");
    println!("cargo:rustc-link-arg={}", obj.display());
    let def = out.join("dwmapi.def");
    std::fs::write(&def, "LIBRARY dwmapi.dll\nEXPORTS\n    DwmGetWindowAttribute\n").unwrap();
    let lib = out.join("libdwmapi.a");
    let status = Command::new("dlltool").args(["-m", "i386:x86-64", "-d"]).arg(&def).arg("-l").arg(&lib).status().expect("GNU dlltool is required");
    assert!(status.success(), "Failed to generate the dwmapi import library");
    println!("cargo:rustc-link-search=native={}", out.display());
}


