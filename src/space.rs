use alloc::{
    borrow::ToOwned,
    fmt,
    string::{String, ToString},
};

use crate::{lowercase, transform};

/// This trait defines a space case conversion.
///
/// In space case, word boundaries are indicated by spaces.
///
/// ## Example:
///
/// ```rust
/// use heck::ToSpaceCase;
///
/// let sentence = "We carry a new world here, in our hearts.";
/// assert_eq!(sentence.to_space_case(), "we carry a new world here in our hearts");
/// ```
pub trait ToSpaceCase: ToOwned {
    /// Convert this type to space case.
    fn to_space_case(&self) -> Self::Owned;
}

impl ToSpaceCase for str {
    fn to_space_case(&self) -> String {
        AsSpaceCase(self).to_string()
    }
}

/// This wrapper performs a space case conversion in [`fmt::Display`].
///
/// ## Example:
///
/// ```
/// use heck::AsSpaceCase;
///
/// let sentence = "We carry a new world here, in our hearts.";
/// assert_eq!(format!("{}", AsSpaceCase(sentence)), "we carry a new world here in our hearts");
/// ```
pub struct AsSpaceCase<T: AsRef<str>>(pub T);

impl<T: AsRef<str>> fmt::Display for AsSpaceCase<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        transform(self.0.as_ref(), lowercase, |f| write!(f, " "), f)
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use super::{AsSpaceCase, ToSpaceCase};

    macro_rules! t {
        ($t:ident : $s1:expr => $s2:expr) => {
            #[test]
            fn $t() {
                assert_eq!($s1.to_space_case(), $s2);
                assert_eq!(format!("{}", AsSpaceCase($s1)), $s2);
            }
        };
    }

    t!(test1: "CamelCase" => "camel case");
    t!(test2: "This is Human case." => "this is human case");
    t!(test3: "MixedUP CamelCase, with some Spaces" => "mixed up camel case with some spaces");
    t!(test4: "mixed_up_ snake_case with some _spaces" => "mixed up snake case with some spaces");
    t!(test5: "kebab-case" => "kebab case");
    t!(test6: "SHOUTY_SNAKE_CASE" => "shouty snake case");
    t!(test7: "snake_case" => "snake case");
    t!(test8: "this-contains_ ALLKinds OfWord_Boundaries" => {
        "this contains all kinds of word boundaries"
    });
    t!(test9: "XΣXΣ baﬄe" => "xσxς baﬄe");
    t!(test10: "XMLHttpRequest" => "xml http request");
    t!(test11: "FIELD_NAME11" => "field name11");
    t!(test12: "99BOTTLES" => "99bottles");
    t!(test13: "FieldNamE11" => "field nam e11");
    t!(test14: "abc123def456" => "abc123def456");
    t!(test15: "abc123DEF456" => "abc123 def456");
}
