use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=packaging/macos/Info.plist.in");
    #[cfg(windows)]
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_version_info();
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")
        || env::var_os("CARGO_FEATURE_APP").is_some()
    {
        return;
    }
    // A standalone macOS server has no .app/Contents/Info.plist. Include
    // the product identity and privacy purpose strings in the Mach-O itself.
    let plist = include_str!("packaging/macos/Info.plist.in")
        .replace("@NAME@", "CodeAny")
        .replace("@BUNDLE_ID@", "ai.codeany.server")
        .replace("@VERSION@", env!("CARGO_PKG_VERSION"))
        .replace("@ICON_ENTRY@", "");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("CodeAny-Info.plist");
    fs::write(&path, plist).unwrap();
    // Pass the path as its own argument (a workspace path can contain commas).
    for arg in ["-sectcreate", "__TEXT", "__info_plist"] {
        println!("cargo:rustc-link-arg-bin=codeany=-Xlinker");
        println!("cargo:rustc-link-arg-bin=codeany={arg}");
    }
    println!("cargo:rustc-link-arg-bin=codeany=-Xlinker");
    println!("cargo:rustc-link-arg-bin=codeany={}", path.display());
}

/// Embed Windows VERSIONINFO resource metadata into `codeany.exe` using
/// the standard Windows SDK `rc.exe` (zero extra build dependencies).
#[cfg(windows)]
fn embed_windows_version_info() {
    use std::process::Command;

    let version = env!("CARGO_PKG_VERSION");
    let mut parts = version.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    let numeric_ver = format!("{major},{minor},{patch},0");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR not set"));
    let rc_path = out_dir.join("codeany.rc");
    let res_path = out_dir.join("codeany.res");

    let rc = format!(
        r#"1 VERSIONINFO
FILEVERSION {numeric_ver}
PRODUCTVERSION {numeric_ver}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "CodeAny Fork\0"
      VALUE "FileDescription", "CodeAny - Local-first coding agent\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "InternalName", "codeany.exe\0"
      VALUE "LegalCopyright", "MIT License\0"
      VALUE "OriginalFilename", "codeany.exe\0"
      VALUE "ProductName", "CodeAny\0"
      VALUE "ProductVersion", "{version}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );

    if let Err(err) = fs::write(&rc_path, rc) {
        println!("cargo:warning=failed to write codeany.rc: {err}");
        return;
    }

    let rc_exe = find_rc_exe();
    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg-bins={}", res_path.display());
            println!("cargo:rerun-if-changed=build.rs");
            println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
        }
        Ok(s) => {
            println!(
                "cargo:warning={} exited with {s}; skipping VERSIONINFO resource",
                rc_exe.display()
            );
        }
        Err(err) => {
            println!(
                "cargo:warning={} not found ({err}); skipping VERSIONINFO resource",
                rc_exe.display()
            );
        }
    }
}

/// Locate `rc.exe` on `PATH`, falling back to the newest installed Windows 10/11 SDK
/// directory (GitHub Actions `windows-*` runners do not put SDK bins on default `PATH`).
#[cfg(windows)]
fn find_rc_exe() -> PathBuf {
    use std::process::Command;

    if Command::new("rc.exe")
        .arg("/?")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
    {
        return PathBuf::from("rc.exe");
    }

    let arch_dir = if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") {
        "arm64"
    } else {
        "x64"
    };

    for root in [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ] {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        let mut versions: Vec<_> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with("10."))
            .map(|e| e.path())
            .collect();
        versions.sort();
        versions.reverse();
        for dir in versions {
            let candidate = dir.join(arch_dir).join("rc.exe");
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    PathBuf::from("rc.exe")
}
