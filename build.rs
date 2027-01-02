use sha2::{Digest, Sha256};
use std::{fmt::Write as _, fs, io::Write as _, path::PathBuf};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn pack_engine() {
    println!("cargo:rerun-if-env-changed=WISPX_ENGINE_DIR");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let mut files: Vec<PathBuf> = std::env::var_os("WISPX_ENGINE_DIR")
        .filter(|folder| windows && !folder.is_empty())
        .map(|folder| {
            println!(
                "cargo:rerun-if-changed={}",
                PathBuf::from(&folder).display()
            );
            fs::read_dir(folder)
                .expect("read WISPX_ENGINE_DIR")
                .map(|file| file.expect("read WISPX_ENGINE_DIR").path())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let mut hash = Sha256::new();
    let mut entries = String::new();
    for file in &files {
        let name = file
            .file_name()
            .and_then(|name| name.to_str())
            .expect("a UTF-8 engine file name");
        let bytes = fs::read(file).expect("read engine file");
        hash.update(name);
        hash.update(&bytes);
        let packed = out.join(format!("{name}.gz"));
        let mut encoder = flate2::write::GzEncoder::new(
            fs::File::create(&packed).expect("create packed engine file"),
            flate2::Compression::best(),
        );
        encoder.write_all(&bytes).expect("pack engine file");
        encoder.finish().expect("pack engine file");
        write!(
            entries,
            "Packed {{ name: {name:?}, sha256: {:?}, bytes: include_bytes!({packed:?}) }},",
            hex(&Sha256::digest(&bytes))
        )
        .expect("write to a string");
    }
    let id = hex(&hash.finalize()[..8]);
    fs::write(
        out.join("engine.rs"),
        format!("const ID: &str = {id:?};\nstatic FILES: &[Packed] = &[{entries}];\n"),
    )
    .expect("write engine list");
}

fn version_macros() -> [String; 2] {
    let variable = |name: &str| std::env::var(name).expect(name);
    let numbers = ["MAJOR", "MINOR", "PATCH"]
        .map(|part| variable(&format!("CARGO_PKG_VERSION_{part}")))
        .join(",");
    [
        format!("WISPX_VERSION={}", variable("CARGO_PKG_VERSION")),
        format!("WISPX_VERSION_NUMBERS={numbers},0"),
    ]
}

fn main() {
    pack_engine();
    for path in [
        "assets/wispx.rc",
        "assets/wispx.ico",
        "assets/wispx.manifest",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
            // embed-resource selects RC syntax from the build host on MSVC. Use
            // the same windres command on both hosts when targeting Windows GNU.
            let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"))
                .join("wispx-resource.o");
            let compiler = std::env::var_os("RC_x86_64_pc_windows_gnu")
                .unwrap_or_else(|| "x86_64-w64-mingw32-windres".into());
            let status = std::process::Command::new(compiler)
                .args(version_macros().map(|version| format!("-D{version}")))
                .args(["-I", "assets", "-i", "assets/wispx.rc", "-O", "coff", "-o"])
                .arg(&output)
                .status()
                .expect("run Windows GNU resource compiler");
            assert!(
                status.success(),
                "compile Windows GNU icon, manifest and version resources"
            );
            println!("cargo:rustc-link-arg-bin=WispX={}", output.display());
        } else {
            embed_resource::compile("assets/wispx.rc", version_macros())
                .manifest_required()
                .expect("compile WispX icon, manifest and version resources");
        }
    }
}
