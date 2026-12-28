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
}
