//! Limits of every supported integer type.

use toli::{ArgumentType, IATool, ToolError};

/// Declares, for one integer type, a tool that returns its argument and the tests of its limits.
/// `i128` holds the values just outside the range of every tested type.
macro_rules! integer_limit_tests {
    ($rust_type:ident, $variant:ident) => {
        mod $rust_type {
            use super::*;
            use toli::tool;

            #[tool]
            pub fn echo(value: $rust_type) -> $rust_type {
                value
            }

            fn call(value: i128) -> Result<$rust_type, ToolError> {
                EchoTool.call(format!(r#"{{"value": {value}}}"#))
            }

            fn assert_rejected(value: i128) {
                let error = call(value).unwrap_err();

                assert!(matches!(
                    error,
                    ToolError::InvalidArgument { name, expected: ArgumentType::$variant }
                        if name == "value"
                ));
            }

            #[test]
            fn accepts_min() {
                assert_eq!(call($rust_type::MIN.into()).unwrap(), $rust_type::MIN);
            }

            #[test]
            fn accepts_max() {
                assert_eq!(call($rust_type::MAX.into()).unwrap(), $rust_type::MAX);
            }

            #[test]
            fn rejects_below_min() {
                assert_rejected(i128::from($rust_type::MIN) - 1);
            }

            #[test]
            fn rejects_above_max() {
                assert_rejected(i128::from($rust_type::MAX) + 1);
            }
        }
    };
}

integer_limit_tests!(i8, I8);
integer_limit_tests!(u8, U8);
integer_limit_tests!(i16, I16);
integer_limit_tests!(u16, U16);
integer_limit_tests!(i32, I32);
integer_limit_tests!(u32, U32);
integer_limit_tests!(i64, I64);
integer_limit_tests!(u64, U64);
