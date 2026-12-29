pub enum Filter<'a> {
    StartsWith(char),
    LongerThan(usize),
    Contains(&'a str),
}
