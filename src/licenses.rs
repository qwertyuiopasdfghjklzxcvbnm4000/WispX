use std::{fs, io, path::Path, process::Command, thread};

pub const NOTICE: &str = "Free software under the GNU GPL, version 3 or later, with no warranty.";
pub const SOURCE: &str = env!("CARGO_PKG_REPOSITORY");

const FILES: [(&str, &[u8]); 4] = [
    ("LICENSE.txt", include_bytes!("../LICENSE")),
    (
        "THIRD-PARTY.txt",
        include_bytes!("../licenses/THIRD-PARTY.txt"),
    ),
    ("RUST-STD.html", include_bytes!("../licenses/RUST-STD.html")),
    ("INVENTORY.md", include_bytes!("../licenses/INVENTORY.md")),
];

pub fn export(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for (name, text) in FILES {
        fs::write(folder.join(name), text)?;
    }
    Ok(())
}

pub fn remove(folder: &Path) {
    for (name, _) in FILES {
        let _ = fs::remove_file(folder.join(name));
    }
    let _ = fs::remove_dir(folder);
}

pub fn show() -> Result<(), String> {
    const OPENER: &str = if cfg!(windows) {
        "explorer.exe"
    } else {
        "xdg-open"
    };
    let folder = crate::settings::data_dir()
        .map_err(|error| error.to_string())?
        .join("licenses");
    export(&folder).map_err(|error| format!("Couldn't save the licenses: {error}"))?;
    let mut opened = Command::new(OPENER)
        .arg(&folder)
        .spawn()
        .map_err(|_| format!("The licenses are in {}", folder.display()))?;
    thread::spawn(move || opened.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::download::tests::Folder;

    #[test]
    fn the_program_carries_its_license_and_every_notice() {
        let folder = Folder::new();
        let licenses = folder.0.join("licenses");
        export(&licenses).expect("export");
        let read = |name: &str| fs::read_to_string(licenses.join(name)).expect(name);
        assert!(read("LICENSE.txt").contains("Version 3, 29 June 2007"));
        let notices = read("THIRD-PARTY.txt");
        for part in [
            "Hanken Grotesk",
            "Cantarell",
            "Dave Gandy",
            "The ggml authors",
            "MCF Gthread",
            "GNU LESSER GENERAL PUBLIC LICENSE",
        ] {
            assert!(notices.contains(part), "{part}");
        }
        assert!(read("RUST-STD.html").contains("The Rust Standard Library"));
        fs::write(licenses.join("mine.txt"), b"mine").expect("file");
        remove(&licenses);
        let left: Vec<_> = fs::read_dir(&licenses).expect("folder").flatten().collect();
        assert_eq!(left.len(), 1, "{left:?}");
    }
}
