//! Contains the [`UnknownKeyword`] and [`NotAMultiOp`] errors of the keyword types.

use crate::{
    AssignOp, BinaryComparison, BinaryOp, DurationOperator, Interval, MultiOp, Optimization,
    Requirement, TimeSpecifier, TimedAssignOperator,
};
use std::str::FromStr;

/// A string that is not one of the keywords of a PDDL type, e.g. `"incr"` for an
/// [`AssignOp`](crate::AssignOp).
///
/// The error of every keyword type's `TryFrom<&str>` and `FromStr`, which ignore
/// ASCII case like the parser.
///
/// ## Example
/// ```
/// # use pddl::AssignOp;
/// let error = AssignOp::try_from("incr").unwrap_err();
/// assert_eq!(error.found(), "incr");
/// assert_eq!(error.expected(), "assignment operator");
/// assert_eq!(error.to_string(), "`incr` is not a valid assignment operator");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{found}` is not a valid {expected}")]
pub struct UnknownKeyword {
    /// What kind of keyword was expected, e.g. `"assignment operator"`.
    expected: &'static str,
    /// The string that was found instead.
    found: String,
}

impl UnknownKeyword {
    /// Creates the error for `found`, which is not a valid `expected`.
    pub(crate) fn new(expected: &'static str, found: &str) -> Self {
        Self {
            expected,
            found: found.to_string(),
        }
    }

    /// Looks up the value of the keyword `found` in `table`, ignoring ASCII case
    /// as the parser does.
    ///
    /// # Errors
    /// Returns the error for `found`, which is not a valid `expected`, if no
    /// keyword in `table` matches.
    pub(crate) fn lookup<T: Clone>(
        expected: &'static str,
        found: &str,
        table: &[(&str, T)],
    ) -> Result<T, Self> {
        table
            .iter()
            .find(|(keyword, _)| keyword.eq_ignore_ascii_case(found))
            .map(|(_, value)| value.clone())
            .ok_or_else(|| Self::new(expected, found))
    }

    /// Returns what kind of keyword was expected, e.g. `"assignment operator"`.
    #[must_use]
    pub const fn expected(&self) -> &'static str {
        self.expected
    }

    /// Returns the string that was found instead.
    #[must_use]
    pub fn found(&self) -> &str {
        &self.found
    }
}

/// Implements [`FromStr`] for keyword types through their `TryFrom<&str>`.
macro_rules! impl_from_str {
    ($($ty:ident),+ $(,)?) => {$(
        impl FromStr for $ty {
            type Err = UnknownKeyword;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::try_from(value)
            }
        }
    )+};
}

impl_from_str!(
    AssignOp,
    BinaryComparison,
    BinaryOp,
    DurationOperator,
    Interval,
    MultiOp,
    Optimization,
    Requirement,
    TimeSpecifier,
    TimedAssignOperator,
);

/// A [`BinaryOp`] that has no [`MultiOp`](crate::MultiOp) equivalent: `-` or `/`.
///
/// The error of `MultiOp::try_from(BinaryOp)`.
///
/// ## Example
/// ```
/// # use pddl::{BinaryOp, MultiOp};
/// let error = MultiOp::try_from(BinaryOp::Division).unwrap_err();
/// assert_eq!(error.op(), BinaryOp::Division);
/// assert_eq!(error.to_string(), "`/` is not a multi-operand operation");
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a multi-operand operation")]
pub struct NotAMultiOp(pub(crate) BinaryOp);

impl NotAMultiOp {
    /// Returns the operation that has no [`MultiOp`](crate::MultiOp) equivalent.
    #[must_use]
    pub const fn op(&self) -> BinaryOp {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use assert2::check;

    /// Every keyword type reports the input and what it expected.
    #[test]
    fn keyword_types_report_unknown_keywords() {
        macro_rules! unknown {
            ($ty:ty, $expected:literal) => {{
                let error = <$ty>::try_from("incr").unwrap_err();
                check!(error == UnknownKeyword::new($expected, "incr"));
                check!(error.to_string() == format!("`incr` is not a valid {}", $expected));
                check!(error.found() == "incr" && error.expected() == $expected);
                let parsed: Result<$ty, _> = "incr".parse();
                check!(parsed == Err(error));
            }};
        }
        unknown!(AssignOp, "assignment operator");
        unknown!(TimedAssignOperator, "timed assignment operator");
        unknown!(BinaryComparison, "binary comparison");
        unknown!(BinaryOp, "binary operator");
        unknown!(MultiOp, "multi-operand operator");
        unknown!(Optimization, "optimization");
        unknown!(DurationOperator, "duration operator");
        unknown!(Interval, "interval");
        unknown!(TimeSpecifier, "time specifier");
        unknown!(Requirement, "requirement key");
    }

    /// `FromStr` accepts the same keywords as `TryFrom<&str>`, in any case.
    #[test]
    fn keyword_types_parse() {
        check!("increase".parse() == Ok(AssignOp::Increase));
        check!("INCREASE".parse() == Ok(TimedAssignOperator::Increase));
        check!(":strips".parse() == Ok(Requirement::Strips));
    }

    /// Only `-` and `/` have no multi-operand form.
    #[test]
    fn subtraction_is_not_a_multi_op() {
        check!(MultiOp::try_from(BinaryOp::Subtraction) == Err(NotAMultiOp(BinaryOp::Subtraction)));
        check!(MultiOp::try_from(BinaryOp::Addition) == Ok(MultiOp::Addition));
        check!(NotAMultiOp(BinaryOp::Division).op() == BinaryOp::Division);
    }
}
