pub const LICENSE: &str = "MIT license";
pub const SOURCE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/";

#[derive(Debug, Eq, PartialEq)]
pub struct Entry {
    pub id: &'static str,
    pub name: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub english: bool,
    pub speed: u8,
    pub accuracy: u8,
    pub about: &'static str,
}
impl Entry {
    pub fn recommended(&self) -> bool {
        self.id == RECOMMENDED.id
    }
}

pub static RECOMMENDED: &Entry = &CATALOG[3];
pub static CATALOG: [Entry; 7] = [
    Entry {
        id: "tiny",
        name: "Tiny",
        file: "ggml-tiny.bin",
        size: 77_691_713,
        sha256: "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
        english: false,
        speed: 5,
        accuracy: 1,
        about: "For older computers. Expect to fix words now and then.",
    },
    Entry {
        id: "base",
        name: "Base",
        file: "ggml-base.bin",
        size: 147_951_465,
        sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
        english: false,
        speed: 4,
        accuracy: 2,
        about: "Quick on most laptops, and fine for clear speech.",
    },
    Entry {
        id: "base-english",
        name: "Base English",
        file: "ggml-base.en-q5_1.bin",
        size: 59_721_011,
        sha256: "4baf70dd0d7c4247ba2b81fafd9c01005ac77c2f9ef064e00dcf195d0e2fdd2f",
        english: true,
        speed: 5,
        accuracy: 2,
        about: "The smallest download. Better than Tiny if you only speak English.",
    },
    Entry {
        id: "small",
        name: "Small",
        file: "ggml-small-q5_1.bin",
        size: 190_085_487,
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
        english: false,
        speed: 3,
        accuracy: 3,
        about: "The best place to start. Accurate, and still quick without a graphics card.",
    },
    Entry {
        id: "small-english",
        name: "Small English",
        file: "ggml-small.en-q5_1.bin",
        size: 190_098_681,
        sha256: "bfdff4894dcb76bbf647d56263ea2a96645423f1669176f4844a1bf8e478ad30",
        english: true,
        speed: 3,
        accuracy: 4,
        about: "Like Small, tuned for English.",
    },
    Entry {
        id: "turbo",
        name: "Large Turbo",
        file: "ggml-large-v3-turbo-q5_0.bin",
        size: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
        english: false,
        speed: 2,
        accuracy: 5,
        about: "Close to the best there is. Comfortable with a graphics card.",
    },
    Entry {
        id: "large",
        name: "Large",
        file: "ggml-large-v3-q5_0.bin",
        size: 1_081_140_203,
        sha256: "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1",
        english: false,
        speed: 1,
        accuracy: 5,
        about: "For difficult audio and less common languages. Slow without a graphics card.",
    },
];

pub fn find(id: &str) -> Option<&'static Entry> {
    CATALOG.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn entries_are_distinct_pinned_and_safe_to_store() {
        let distinct = |value: fn(&Entry) -> &str| {
            CATALOG.iter().map(value).collect::<BTreeSet<_>>().len() == CATALOG.len()
        };
        assert!(distinct(|e| e.id) && distinct(|e| e.file) && distinct(|e| e.sha256));
        for entry in &CATALOG {
            assert!(entry.sha256.len() == 64);
            assert!(entry.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(!entry.file.contains(['/', '\\']) && entry.file.ends_with(".bin"));
            assert_eq!(entry.english, entry.file.contains(".en"));
            assert!((1..=5).contains(&entry.speed) && (1..=5).contains(&entry.accuracy));
        }
        assert_eq!(RECOMMENDED.id, "small");
        assert!(SOURCE.starts_with("https://huggingface.co/") && SOURCE.ends_with('/'));
    }
}
