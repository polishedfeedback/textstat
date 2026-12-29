use crate::describe::Describe;
pub enum Filter<'a> {
    StartsWith(char),
    LongerThan(usize),
    Contains(&'a str),
}

impl Describe for Filter<'_> {
    fn kind(&self) -> &'static str {
        "Filter"
    }

    fn details(&self) -> String {
        match self {
            Filter::StartsWith(c) => format!("starts with {:?}", c),
            Filter::Contains(s) => format!("contains {:?}", s),
            Filter::LongerThan(u) => format!("longer than {} letters", u),
        }
    }
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn filter_using_starts_with_should_return_exact_string() {
        let f = Filter::StartsWith('c');

        assert_eq!(f.describe(), "Filter: starts with 'c'");
    }

    #[test]
    fn filter_using_contains_should_return_exact_string() {
        let f = Filter::Contains("he");
        assert_eq!(f.describe(), "Filter: contains \"he\"");
    }

    #[test]
    fn filter_using_longer_than_should_return_exact_string() {
        let f = Filter::LongerThan(4);
        assert_eq!(f.describe(), "Filter: longer than 4 letters");
    }
}
