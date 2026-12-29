use crate::{describe::Describe, filter::Filter};

pub struct Report<'a> {
    text: &'a str,
}

impl<'a> Report<'a> {
    pub fn new(text: &'a str) -> Self {
        Report { text }
    }

    pub fn word_count(&self) -> usize {
        let words = self.text.split_whitespace();
        words.count()
    }

    pub fn longest_word(&self) -> Option<&'a str> {
        let mut text = "";
        for word in self.text.split_whitespace() {
            if word.len() > text.len() {
                text = word;
            }
        }
        match text {
            "" => None,
            e => Some(e),
        }
    }

    pub fn matching(&self, filter: &Filter) -> Vec<&'a str> {
        let mut v = vec![];
        match filter {
            Filter::StartsWith(char) => {
                for word in self.text.split_whitespace() {
                    if word.starts_with(*char) {
                        v.push(word);
                    }
                }
            }
            Filter::LongerThan(size) => {
                for word in self.text.split_whitespace() {
                    if word.len() > *size {
                        v.push(word);
                    }
                }
            }
            Filter::Contains(s) => {
                for word in self.text.split_whitespace() {
                    if word.contains(s) {
                        v.push(word);
                    }
                }
            }
        }
        v
    }
}

impl Describe for Report<'_> {
    fn kind(&self) -> &'static str {
        "Report"
    }
    fn details(&self) -> String {
        let lw = match self.longest_word() {
            Some(e) => format!("{} words, longest {:?}", self.word_count(), e),
            None => format!("0 words"),
        };

        lw.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_counts_three_words() {
        let r = Report::new("I love Rust");
        assert_eq!(r.word_count(), 3)
    }

    #[test]
    fn word_count_returns_zero_for_empty() {
        let r = Report::new("");
        assert_eq!(r.word_count(), 0)
    }

    #[test]
    fn longest_word_returns_some_for_valid_text() {
        let r = Report::new("I really love Rust");
        assert_eq!(r.longest_word(), Some("really"))
    }

    #[test]
    fn longest_word_returns_none_for_empty() {
        let r = Report::new("");
        assert_eq!(r.longest_word(), None)
    }

    #[test]
    fn longest_word_outlives_report() {
        let text = String::from("I really love Rust");
        let word;
        {
            let r = Report::new(&text);
            word = r.longest_word();
        }
        assert_eq!(word, Some("really"));
    }

    #[test]
    fn matching_using_starts_with_returns_vector() {
        let r = Report::new("I really love Golang");
        let v = r.matching(&Filter::StartsWith('G'));

        assert_eq!(v, vec!["Golang"]);
    }

    #[test]
    fn matching_with_no_matching_returns_empty() {
        let r = Report::new("I really love Golang");
        let v = r.matching(&Filter::StartsWith('g'));
        assert!(v.is_empty());
    }

    #[test]
    fn matching_using_longer_than_returns_vector() {
        let r = Report::new("I really love Golang");
        let v = r.matching(&Filter::LongerThan(5));

        assert_eq!(v, vec!["really", "Golang"]);
    }

    #[test]
    fn matching_with_no_matching_longer_returns_empty() {
        let r = Report::new("I really love Golang");
        let v = r.matching(&Filter::LongerThan(7));

        assert!(v.is_empty());
    }

    #[test]
    fn matching_using_contains_returns_vector() {
        let r = Report::new("I really love Golang");
        let v = r.matching(&Filter::Contains("l"));

        assert_eq!(v, vec!["really", "love", "Golang"]);

        let v = r.matching(&Filter::Contains("lang"));
        assert_eq!(v, vec!["Golang"]);
    }

    #[test]
    fn matching_with_no_contains_returns_empty() {
        let r = Report::new("I really love Golang");
        let v = r.matching(&Filter::Contains("Gibberish"));

        assert!(v.is_empty());
    }

    #[test]
    fn matching_outlives_report() {
        let text = String::from("I really love Rust");
        let v;
        {
            let needle = String::from("l");
            let r = Report::new(&text);
            v = r.matching(&Filter::Contains(&needle));
        }
        assert_eq!(v, vec!["really", "love"]);
    }

    #[test]
    fn describe_with_report_should_return_exact_string() {
        let r = Report::new("hello world");
        assert_eq!(r.describe(), "Report: 2 words, longest \"hello\"");

        let r = Report::new("");
        assert_eq!(r.describe(), "Report: 0 words");
    }
}
