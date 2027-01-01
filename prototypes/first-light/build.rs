#[path = "src/emblem.rs"]
mod emblem;
use std::{env, fs, path::PathBuf, process::Command};

// Use the Windows SDK already used by an MSVC build. A missing resource
// compiler leaves the runtime window icon and the portable .ico intact.
fn main() {
    println!("cargo:rerun-if-changed=src/emblem.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut icon = vec![0u8, 0, 1, 0, 4, 0];
    let mut bits = Vec::new();
    for n in [16u32, 32, 64, 128] {
        let pad = n.div_ceil(32) * 4 * n;
        let len = 40 + n * n * 4 + pad;
        icon.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        icon.extend(len.to_le_bytes());
        icon.extend((6 + 4 * 16 + bits.len() as u32).to_le_bytes());
        for field in [40, n, n * 2, 32 << 16 | 1, 0, n * n * 4, 0, 0, 0, 0] {
            bits.extend(field.to_le_bytes());
        }
        let buf = emblem::lantern(n);
        for row in buf.chunks_exact(4 * n as usize).rev() {
            for p in row.as_chunks::<4>().0 {
                bits.extend([p[2], p[1], p[0], p[3]]);
            }
        }
        bits.resize(bits.len() + pad as usize, 0);
    }
    icon.extend(bits);
    fs::write(out.join("FirstLight.ico"), icon).unwrap();
    if env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-msvc") {
        return;
    }
    fs::write(out.join("icon.rc"), "1 ICON \"FirstLight.ico\"\r\n").unwrap();
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let rc = fs::read_dir(kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    if Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "/fo", "icon.res", "icon.rc"])
        .status()
        .is_ok_and(|s| s.success())
    {
        println!(
            "cargo:rustc-link-arg-bin=first-light={}",
            out.join("icon.res").display()
        );
    } else {
        println!("cargo:warning=Explorer icon skipped. No working Windows resource compiler.");
    }
}
