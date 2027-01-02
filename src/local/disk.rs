use std::{io, path::Path};

const RESERVE: u64 = 256 * 1024 * 1024;

pub fn free(path: &Path) -> io::Result<u64> {
    fs4::available_space(path)
}

pub fn shortage(needed: u64, free: u64) -> Option<String> {
    let needed = needed.saturating_add(RESERVE);
    (free < needed).then(|| {
        format!(
            "Not enough disk space. Free up {} and try again",
            size(needed - free)
        )
    })
}

pub fn size(bytes: u64) -> String {
    const MB: f64 = 1_000_000.0;
    let bytes = bytes as f64;
    if bytes >= 1000.0 * MB {
        format!("{:.1} GB", bytes / (1000.0 * MB))
    } else {
        format!("{} MB", (bytes / MB).round())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reserve_stays_free_and_shortages_say_how_much() {
        assert_eq!(shortage(1000, RESERVE + 1000), None);
        let message = shortage(190_000_000, RESERVE).expect("short");
        assert!(message.contains("190 MB"), "{message}");
        assert!(shortage(u64::MAX, u64::MAX - 1).is_some());
        assert!(free(&std::env::temp_dir()).expect("free space") > 0);
    }

    #[test]
    fn sizes_read_naturally() {
        assert_eq!(size(77_691_713), "78 MB");
        assert_eq!(size(1_081_140_203), "1.1 GB");
        assert_eq!(size(0), "0 MB");
    }
}
