const LONGEST: usize = 4;
const JOINED: usize = 5;

fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn core(word: &str) -> (usize, usize) {
    let start = word.find(char::is_alphanumeric).unwrap_or(word.len());
    let end = word
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphanumeric())
        .map_or(start, |(at, c)| at + c.len_utf8());
    (start, end)
}

struct Entry<'a> {
    key: String,
    text: &'a str,
    before: &'a str,
    after: &'a str,
}
impl<'a> Entry<'a> {
    fn new(text: &'a str) -> Self {
        let text = text.trim();
        let (start, end) = core(text);
        Self {
            key: key(text),
            text,
            before: &text[..start],
            after: &text[end..],
        }
    }
    fn found(&self, text: &str, copied: usize, from: usize, to: usize) -> Option<(usize, usize)> {
        let (mut from, mut to) = (from, to);
        if text[copied..from].ends_with(self.before) {
            from -= self.before.len();
        }
        if text[to..].starts_with(self.after) {
            to += self.after.len();
        }
        (!text[to..].starts_with(['+', '#'])).then_some((from, to))
    }
}

pub fn apply(text: &str, dictionary: &[String]) -> String {
    let entries: Vec<Entry> = dictionary
        .iter()
        .map(|entry| Entry::new(entry))
        .filter(|entry| !entry.key.is_empty())
        .collect();
    if entries.is_empty() {
        return text.to_owned();
    }
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(at),
            (true, Some(from)) => {
                words.push((from, at));
                start = None;
            }
            _ => {}
        }
    }
    let (mut result, mut copied, mut index) = (String::with_capacity(text.len()), 0, 0);
    while index < words.len() {
        let found = (1..=LONGEST.min(words.len() - index))
            .rev()
            .find_map(|count| {
                let (from, to) = (words[index].0, words[index + count - 1].1);
                let (head, tail) = core(&text[from..to]);
                let (from, to) = (from + head, from + tail);
                let spoken = key(&text[from..to]);
                entries
                    .iter()
                    .rev()
                    .filter(|entry| {
                        entry.key == spoken
                            && (count == 1
                                || entry.text.split_whitespace().count() == count
                                || entry.key.chars().count() >= JOINED)
                    })
                    .filter_map(|entry| {
                        let (start, end) = entry.found(text, copied, from, to)?;
                        let matched = (from - start) + (end - to);
                        let complete = matched == entry.before.len() + entry.after.len();
                        Some(((matched, complete), (start, end, entry.text, count)))
                    })
                    .max_by_key(|(rank, _)| *rank)
                    .map(|(_, found)| found)
            });
        match found {
            Some((from, to, entry, count)) => {
                result.push_str(&text[copied..from]);
                result.push_str(entry);
                copied = to;
                index += count;
            }
            None => index += 1,
        }
    }
    result.push_str(&text[copied..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_spelling_replaces_whole_words_only() {
        let dictionary = ["WispX", "Maya Okonkwo", "src/app.rs", "Zoë", "IT"].map(String::from);
        for (spoken, expected) in [
            ("Open wispx, please.", "Open WispX, please."),
            ("I like Wisp X.", "I like WispX."),
            ("ask maya okonkwo\nabout it", "ask Maya Okonkwo\nabout IT"),
            ("edit src app rs now", "edit src/app.rs now"),
            ("\"wispx\"", "\"WispX\""),
            ("wispxes and wisps", "wispxes and wisps"),
            ("i t works", "i t works"),
            ("zoë", "Zoë"),
            ("  spaced   out  ", "  spaced   out  "),
            ("", ""),
        ] {
            assert_eq!(apply(spoken, &dictionary), expected);
        }
        assert_eq!(apply("as is", &[]), "as is");
        assert_eq!(apply("as is", &[" ".into(), "!".into()]), "as is");
    }

    #[test]
    fn canonical_punctuation_is_never_doubled() {
        let dictionary = [
            "C++",
            "C",
            "C#",
            ".NET",
            "Node.js",
            "Yahoo!",
            "(beta)",
            "C++ Builder",
            "¿Qué?",
        ]
        .map(String::from);
        for (spoken, expected) in [
            ("I write C++.", "I write C++."),
            ("c++, c# and c", "C++, C# and C"),
            ("\"C++\" or “c++”?", "\"C++\" or “C++”?"),
            ("use .NET, or net.", "use .NET, or .NET."),
            ("(.net) and ...net", "(.NET) and ...NET"),
            ("node js. Node.js!", "Node.js. Node.js!"),
            ("yahoo, Yahoo! yahoo!!", "Yahoo!, Yahoo! Yahoo!!"),
            ("the (beta) and beta", "the (beta) and (beta)"),
            ("c++ builder's C++ Builder.", "C++ builder's C++ Builder."),
            ("¿qué? qué", "¿Qué? ¿Qué?"),
            ("c++++ and c##", "c++++ and c##"),
        ] {
            let once = apply(spoken, &dictionary);
            assert_eq!(once, expected);
            assert_eq!(apply(&once, &dictionary), once, "{spoken}");
        }
        for (dictionary, text) in [("C#", "C++ is not it."), ("C++", "Nor is C#.")] {
            assert_eq!(apply(text, &[dictionary.into()]), text);
        }
        assert_eq!(apply("c", &["C++".into(), "C#".into()]), "C++");
    }
}
