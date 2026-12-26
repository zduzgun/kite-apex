use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn collect_notices(dir: &Path, include: fn(&Path) -> bool, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", dir.display());
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            collect_notices(&path, include, paths)?;
        } else if kind.is_file() && include(&path) {
            paths.push(path);
        }
    }
    Ok(())
}

fn is_vendor_notice(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            let upper = name.to_ascii_uppercase();
            ["LICENSE", "COPYING", "NOTICE"].iter().any(|prefix| upper.starts_with(prefix))
        })
}

fn main() -> io::Result<()> {
    let mut paths = ["LICENSE", "NOTICE", "LICENSING.md", "PROVENANCE.md", "RELINKING.md"]
        .map(PathBuf::from)
        .to_vec();
    let mut dependencies = Vec::new();
    collect_notices(Path::new("third-party-licenses"), |_| true, &mut dependencies)?;
    collect_notices(Path::new("vendor"), is_vendor_notice, &mut dependencies)?;
    dependencies.sort();
    paths.extend(dependencies);

    let mut bundle = String::new();
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let heading = path.to_string_lossy().replace('\\', "/");
        let contents = fs::read_to_string(&path)
            .map_err(|error| io::Error::new(error.kind(), format!("{heading}: {error}")))?;
        bundle.push_str(&format!("===== {heading} =====\n"));
        bundle.push_str(&contents);
        if !contents.ends_with('\n') {
            bundle.push('\n');
        }
        bundle.push('\n');
    }

    let out = env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR for build scripts");
    if env::var_os("CARGO_FEATURE_METAL_CNN").is_some()
        && env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
    {
        build_metal(Path::new(&out))?;
    }
    fs::write(PathBuf::from(out).join("license-bundle.txt"), bundle)
}

fn build_metal(out: &Path) -> io::Result<()> {
    use std::process::Command;
    let object = out.join("ensemble.o");
    println!("cargo:rerun-if-changed=metal/ensemble.m");
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        _ => return Err(io::Error::other("unsupported Metal target architecture")),
    };
    let clang = Command::new("xcrun")
        .args(["--sdk", "macosx", "clang", "-O3", "-fobjc-arc", "-arch", arch,
               "-mmacosx-version-min=13.2", "-c", "metal/ensemble.m", "-o"])
        .arg(&object).status()?;
    if !clang.success() || !Command::new("xcrun").args(["ar", "rcs"])
        .arg(out.join("libkite_metal.a")).arg(object).status()?.success() {
        return Err(io::Error::other("Metal bridge build failed"));
    }
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=kite_metal");
    for name in ["Foundation", "Metal", "MetalPerformanceShaders", "MetalPerformanceShadersGraph"] {
        println!("cargo:rustc-link-lib=framework={name}");
    }
    println!("cargo:rustc-link-lib=objc");
    Ok(())
}
