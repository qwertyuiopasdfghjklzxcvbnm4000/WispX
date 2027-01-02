use std::collections::{HashMap, HashSet};

const MOST: usize = 6;
const SHORTEST: usize = 4;
const LONGEST: usize = 60;
const COMMON: &str = "a about after all also am an and any are as at back be because been before but by can come could day did do does don't even for from get give go going good got had has have he her here him his how i i'm if in into is it it's its just kind know let let's like look make me mean more most my no not now of okay on one only or other our out over people really right said say see she so some take than that that's the their them then there these they thing things think this those time to two uh um up us use very want was way we we'll we're well went were what when where which who will with would yeah yes you your";

struct Sentence {
    time: String,
    text: String,
    words: Vec<String>,
}

fn spoken(paragraph: &str) -> Option<(&str, &str)> {
    let (time, text) = paragraph.trim().strip_prefix('[')?.split_once("] ")?;
    (!time.contains('–')).then_some((time, text.trim()))
}

fn sentences(transcript: &str) -> Vec<Sentence> {
    let mut found = Vec::new();
    for (time, text) in transcript.split("\n\n").filter_map(spoken) {
        let mut rest = text;
        while !rest.is_empty() {
            let end = rest
                .char_indices()
                .find(|(at, c)| {
                    let after = rest[at + c.len_utf8()..].chars().next();
                    match c {
                        '。' | '！' | '？' => true,
                        '.' | '!' | '?' | '…' => after.is_none_or(char::is_whitespace),
                        _ => false,
                    }
                })
                .map_or(rest.len(), |(at, c)| at + c.len_utf8());
            let sentence = rest[..end].trim();
            rest = rest[end..].trim_start();
            found.push(Sentence {
                time: time.to_owned(),
                text: sentence.to_owned(),
                words: sentence
                    .split_whitespace()
                    .map(|word| {
                        word.trim_matches(|c: char| !c.is_alphanumeric())
                            .to_lowercase()
                    })
                    .filter(|word| !word.is_empty())
                    .collect(),
            });
        }
    }
    found
}

pub fn pick(transcript: &str) -> Vec<String> {
    let common: HashSet<&str> = COMMON.split(' ').collect();
    let sentences = sentences(transcript);
    let telling = |sentence: &Sentence| -> HashSet<String> {
        sentence
            .words
            .iter()
            .filter(|word| word.chars().count() > 2 && !common.contains(word.as_str()))
            .cloned()
            .collect()
    };
    let mut weights: HashMap<String, f64> = HashMap::new();
    for sentence in &sentences {
        for word in telling(sentence) {
            *weights.entry(word).or_default() += 1.0;
        }
    }
    let quotable = |sentence: &Sentence| {
        let spaced = sentence.text.contains(' ');
        !spaced || (SHORTEST..=LONGEST).contains(&sentence.words.len())
    };
    let mut candidates: Vec<usize> = (0..sentences.len())
        .filter(|&index| quotable(&sentences[index]))
        .collect();
    if candidates.is_empty() {
        candidates = (0..sentences.len()).collect();
    }
    let wanted = (sentences.len().div_ceil(4)).clamp(1, MOST);
    let mut picked = Vec::new();
    while picked.len() < wanted && !candidates.is_empty() {
        let score = |index: usize| {
            let words = telling(&sentences[index]);
            let total: f64 = words.iter().map(|word| weights[word]).sum();
            total / (sentences[index].words.len().max(6) as f64).sqrt()
        };
        let best = candidates
            .iter()
            .copied()
            .max_by(|&a, &b| score(a).total_cmp(&score(b)).then(b.cmp(&a)))
            .expect("not empty");
        for word in telling(&sentences[best]) {
            if let Some(weight) = weights.get_mut(&word) {
                *weight *= 0.3;
            }
        }
        candidates.retain(|&index| index != best && sentences[index].text != sentences[best].text);
        picked.push(best);
    }
    picked.sort_unstable();
    picked
        .into_iter()
        .map(|index| {
            let sentence = &sentences[index];
            format!("[{}] {}", sentence.time, sentence.text)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transcript(texts: &[&str]) -> String {
        texts
            .iter()
            .enumerate()
            .map(|(i, text)| format!("[{:02}:{:02}] {text}", i / 2, i % 2 * 30))
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    #[test]
    fn highlights_quote_the_telling_sentences_in_order() {
        let said = transcript(&[
            "Okay. So, yeah, hi there everyone. The onboarding launch is planned for Thursday.",
            "Maya will profile the sign-up form before the onboarding launch. Right. Um, okay.",
            "It was kind of nice out. We had some tea and that was that.",
            "If the sign-up form profile is clean, the launch stays on Thursday. Cool.",
        ]) + "\n\n[02:00–02:30] (not transcribed: Thursday launch onboarding profile form)";
        let picked = pick(&said);
        assert_eq!(picked.len(), 3);
        assert!(
            picked
                .iter()
                .any(|line| line.starts_with("[01:30] If the sign-up"))
        );
        assert!(picked.iter().any(|line| line.contains("Maya will profile")));
        assert!(picked.is_sorted(), "{picked:?}");
        for line in &picked {
            assert!(
                said.contains(line.split_once("] ").expect("time").1),
                "{line}"
            );
            assert!(!line.contains("not transcribed"));
        }
    }

    #[test]
    fn short_repeated_or_unspaced_speech_still_works() {
        assert!(pick("").is_empty());
        assert_eq!(pick(&transcript(&["Hi."])), ["[00:00] Hi."]);
        let repeated = pick(&transcript(&["The same plan again today."; 12]));
        assert_eq!(repeated.len(), 1);
        let japanese = pick(&transcript(&[
            "今日は会議です。発売は木曜日です。",
            "以上です。",
        ]));
        assert_eq!(japanese.len(), 1);
        assert_eq!(
            pick(&transcript(&["Version 2.5 ships today with fixes."])),
            ["[00:00] Version 2.5 ships today with fixes."]
        );
    }
}
