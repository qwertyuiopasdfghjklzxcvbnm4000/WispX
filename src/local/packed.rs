use super::download::{Control, digest, remove};
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

const MANIFEST: &str = "files.sha256";

struct Packed {
    name: &'static str,
    sha256: &'static str,
    bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/engine.rs"));

pub fn unpack(root: &Path) -> io::Result<Option<PathBuf>> {
    if FILES.is_empty() {
        return Ok(None);
    }
    place(root, ID, FILES).map(Some)
}

fn intact(path: &Path, sha256: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| found.is_file())
        && fs::File::open(path)
            .is_ok_and(|file| digest(file, &Control::default(), &|_| {}).as_deref() == Ok(sha256))
}

fn place(root: &Path, id: &str, files: &[Packed]) -> io::Result<PathBuf> {
    let folder = root.join(id);
    fs::create_dir_all(&folder)?;
    let manifest: String = files
        .iter()
        .map(|file| format!("{}  {}\n", file.sha256, file.name))
        .collect();
    crate::settings::atomic_write(&folder.join(MANIFEST), manifest.as_bytes())?;
    for file in files {
        let path = folder.join(file.name);
        if !intact(&path, file.sha256) {
            let mut bytes = Vec::new();
            flate2::read::GzDecoder::new(file.bytes).read_to_end(&mut bytes)?;
            crate::settings::atomic_write(&path, &bytes)?;
        }
    }
    for old in folders(root)?.filter(|old| *old != folder) {
        let _ = discard(&old);
    }
    Ok(folder)
}

fn folders(root: &Path) -> io::Result<impl Iterator<Item = PathBuf>> {
    Ok(fs::read_dir(root)?
        .flatten()
        .filter(|found| found.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|found| found.path()))
}

fn discard(folder: &Path) -> io::Result<()> {
    let manifest = folder.join(MANIFEST);
    for line in fs::read_to_string(&manifest)?.lines() {
        let Some((sha256, name)) = line.split_once("  ") else {
            continue;
        };
        let path = folder.join(name);
        if path.parent() == Some(folder) && intact(&path, sha256) {
            remove(&path)?;
        }
    }
    if fs::read_dir(folder)?.count() == 1 {
        remove(&manifest)?;
        fs::remove_dir(folder)?;
    }
    Ok(())
}

pub fn clear(root: &Path) -> io::Result<()> {
    if !root.exists() {
        return Ok(());
    }
    for folder in folders(root)? {
        let _ = discard(&folder);
    }
    let _ = fs::remove_dir(root);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::download::{hex, tests::Folder};
    use sha2::{Digest, Sha256};
    use std::io::Write;

    fn packed(name: &'static str, content: &[u8]) -> Packed {
        let mut bytes = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        bytes.write_all(content).expect("pack");
        Packed {
            name,
            sha256: hex(&Sha256::digest(content)).leak(),
            bytes: bytes.finish().expect("pack").leak(),
        }
    }

    #[test]
    fn unpacking_repairs_damage_even_when_the_size_still_matches() {
        let root = Folder::new();
        let files = [packed("tool", b"engine")];
        let folder = place(&root.0, "abcd1234", &files).expect("unpack");
        let tool = folder.join("tool");
        assert_eq!(fs::read(&tool).expect("tool"), b"engine");
        for damage in [&b"cut"[..], b"ENGINE"] {
            fs::write(&tool, damage).expect("damage");
            place(&root.0, "abcd1234", &files).expect("unpack");
            assert_eq!(fs::read(&tool).expect("tool"), b"engine");
        }
    }

    #[test]
    fn only_files_wispx_unpacked_are_ever_removed() {
        let root = Folder::new();
        let old = [packed("tool", b"old engine"), packed("library", b"old")];
        let clean = place(&root.0, "00000000", &old).expect("unpack");
        let shared = place(&root.0, "11111111", &old).expect("unpack");
        fs::write(shared.join("notes.txt"), b"mine").expect("note");
        for other in ["22222222", "keep-me!"] {
            fs::create_dir(root.0.join(other)).expect("folder");
            fs::write(root.0.join(other).join("tool"), b"mine").expect("file");
        }
        let current = place(&root.0, "abcd1234", &[packed("tool", b"engine")]).expect("unpack");
        assert!(!clean.exists() && current.join("tool").exists());
        assert!(!shared.join("tool").exists() && shared.join("notes.txt").exists());

        fs::write(root.0.join("outside"), b"old").expect("file");
        let escape = format!("{}  ../outside\n", old[1].sha256);
        fs::write(root.0.join("22222222").join(MANIFEST), escape).expect("manifest");
        clear(&root.0).expect("clear");
        assert!(!current.exists() && root.0.join("outside").exists());
        for other in ["22222222", "keep-me!"] {
            assert!(root.0.join(other).join("tool").exists());
        }
    }
}
