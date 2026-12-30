use crate::describe::Describe;

#[derive(Debug, PartialEq)]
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

pub fn parse_filter(query: &str) -> Result<Filter<'_>, String> {
    match query.split_once(':') {
        Some((name, value)) => match name {
            "starts" => {
                let mut chars = value.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Ok(Filter::StartsWith(c)),
                    _ => Err("starts needs exactly one letter".to_string()),
                }
            }
            "longer" => {
                if !value.chars().all(|c| c.is_ascii_digit()) {
                    return Err("not a number".to_string());
                }
                let u = value.parse::<usize>();
                match u {
                    Ok(u) => Ok(Filter::LongerThan(u)),
                    Err(_) => Err("not a number".to_string()),
                }
            }
            "contains" => {
                if value.is_empty() {
                    Err("contains needs a valid word to match".to_string())
                } else {
                    Ok(Filter::Contains(value))
                }
            }
            _ => Err(format!("unknown filter {name:?}")),
        },
        None => Err("missing: ':' in query".to_string()),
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

    #[test]
    fn parse_filter_longer_for_non_ascii_should_return_error() {
        assert_eq!(parse_filter("longer:abc"), Err("not a number".to_string()));
        assert_eq!(parse_filter("longer:+5"), Err("not a number".to_string()))
    }

    #[test]
    fn parse_filter_using_starts_should_return_ok_for_valid_chars() {
        assert_eq!(parse_filter("starts:c"), Ok(Filter::StartsWith('c')))
    }

    #[test]
    fn parse_filter_using_starts_should_return_err_for_multiple_chars() {
        assert_eq!(
            parse_filter("starts:ce"),
            Err("starts needs exactly one letter".to_string())
        )
    }

    #[test]
    fn parse_filter_using_contains_should_return_err_for_empty_string() {
        assert_eq!(
            parse_filter("contains:"),
            Err("contains needs a valid word to match".to_string())
        )
    }

    #[test]
    fn parse_filter_using_contains_should_return_ok_for_valid_string() {
        assert_eq!(parse_filter("contains:abc"), Ok(Filter::Contains("abc")))
    }

    #[test]
    fn parse_filter_using_longer_should_return_ok_for_valid_number() {
        assert_eq!(parse_filter("longer:4"), Ok(Filter::LongerThan(4)))
    }

    #[test]
    fn parse_filter_without_a_colon_should_return_missing_err() {
        assert_eq!(
            parse_filter("unknown"),
            Err("missing: ':' in query".to_string())
        )
    }

    #[test]
    fn parse_filter_with_an_unknown_command_should_return_unknown_err() {
        assert_eq!(
            parse_filter("blah:x"),
            Err("unknown filter \"blah\"".to_string())
        )
    }

    #[test]
    fn parse_filter_using_start_without_a_char_should_return_err() {
        assert_eq!(
            parse_filter("starts:"),
            Err("starts needs exactly one letter".to_string())
        )
    }
}
