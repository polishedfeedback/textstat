use crate::filter::Filter;

pub trait Describe {
    fn kind(&self) -> &'static str;
    fn details(&self) -> String;
    fn describe(&self) -> String {
        format!("{}: {}", self.kind(), self.details())
    }
}

pub fn describe_all<T>(items: &Vec<T>) -> Vec<String>
where
    T: Describe,
{
    let mut v = vec![];
    for item in items {
        v.push(item.describe());
    }
    v
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn describe_all_using_filter_should_return_exact_vector() {
        let items = vec![
            Filter::StartsWith('C'),
            Filter::Contains("He"),
            Filter::LongerThan(4),
        ];

        let expected = vec![
            "Filter: starts with 'C'",
            "Filter: contains \"He\"",
            "Filter: longer than 4 letters",
        ];

        assert_eq!(describe_all(&items), expected);
    }
}
