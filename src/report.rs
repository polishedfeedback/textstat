pub struct Report<'a> {
    text: &'a str,
}

impl<'a> Report<'a> {
    pub fn new(text: &'a str) -> Self {
        Report { text }
    }

    pub fn word_count(&self) -> usize {
        let words = self.text.split(' ');
        words.count()
    }

    pub fn longest_word(&self) -> Option<&'a str> {
        let mut text = "";
        for word in self.text.split(' ') {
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
    fn print_report_should_return_three_as_word_count() {
        let r = Report {
            text: "I love Rust",
        };
        assert_eq!(r.word_count(), 3)
    }

    #[test]
    fn print_report_should_return_the_longest_word() {
        let r = Report {
            text: "I really love Rust",
        };
        assert_eq!(r.longest_word(), Some("really"))
    }

    #[test]
    fn print_report_should_return_none_for_longest_word() {
        let r = Report { text: "" };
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
