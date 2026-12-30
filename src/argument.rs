//! Conversion of the JSON arguments sent by a model into Rust values.

use crate::{ArgumentType, ToolError};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::str::FromStr;

/// A type that can be received as a tool argument.
///
/// Only the types that implement this trait can be parameters of a tool. For example,
/// `usize` is not supported:
///
/// ```compile_fail,E0277
/// use toli::tool;
///
/// #[tool]
/// pub fn repeat(times: usize) -> String {
///     "a".repeat(times)
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a supported tool argument type",
    label = "unsupported tool argument type",
    note = "supported types: integers from i8 to u64 (i8, u8, i16, u16, i32, u32, i64, u64), f64, bool, String, Vec<T> and Option<T>"
)]
pub trait ToolArgument: Sized {
    /// Whether the argument must be present and not `null`.
    ///
    /// If it is `false`, [`from_json`](Self::from_json) receives `null` for an absent argument.
    const REQUIRED: bool = true;

    /// Returns the type announced to the model for this argument.
    fn argument_type() -> ArgumentType;

    /// Converts a JSON value, returning `None` if it does not represent this type.
    fn from_json(value: &Value) -> Option<Self>;
}

/// Implements [`ToolArgument`] for numbers and booleans.
macro_rules! impl_parsed_argument {
    ($($rust_type:ty => $variant:ident),+ $(,)?) => {
        $(
            impl ToolArgument for $rust_type {
                fn argument_type() -> ArgumentType {
                    ArgumentType::$variant
                }

                fn from_json(value: &Value) -> Option<Self> {
                    deserialize_or_parse(value)
                }
            }
        )+
    };
}

impl_parsed_argument!(
    i8 => I8,
    u8 => U8,
    i16 => I16,
    u16 => U16,
    i32 => I32,
    u32 => U32,
    i64 => I64,
    u64 => U64,
    bool => Boolean,
);

impl ToolArgument for f64 {
    fn argument_type() -> ArgumentType {
        ArgumentType::Float
    }

    fn from_json(value: &Value) -> Option<Self> {
        // Parsing text also yields NaN and infinity, which JSON numbers cannot be.
        deserialize_or_parse(value).filter(|number: &f64| number.is_finite())
    }
}

/// Models often send numbers and booleans as strings, so those are parsed too.
fn deserialize_or_parse<T: DeserializeOwned + FromStr>(value: &Value) -> Option<T> {
    T::deserialize(value)
        .ok()
        .or_else(|| value.as_str()?.parse().ok())
}

impl ToolArgument for String {
    fn argument_type() -> ArgumentType {
        ArgumentType::Text
    }

    fn from_json(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_string)
    }
}

impl<T: ToolArgument> ToolArgument for Vec<T> {
    fn argument_type() -> ArgumentType {
        ArgumentType::Vec(Box::new(T::argument_type()))
    }

    fn from_json(value: &Value) -> Option<Self> {
        value.as_array()?.iter().map(T::from_json).collect()
    }
}

impl<T: ToolArgument> ToolArgument for Option<T> {
    const REQUIRED: bool = false;

    fn argument_type() -> ArgumentType {
        T::argument_type()
    }

    fn from_json(value: &Value) -> Option<Self> {
        if value.is_null() {
            Some(None)
        } else {
            T::from_json(value).map(Some)
        }
    }
}

/// The arguments of a single tool call.
#[derive(Debug)]
pub struct ToolArguments(Map<String, Value>);

impl ToolArguments {
    /// Parses the JSON object that holds the arguments of a tool call.
    ///
    /// Blank text and `null` mean that there are no arguments.
    ///
    /// # Errors
    ///
    /// Returns [`ToolError::InvalidJson`] if the text is not valid JSON, and
    /// [`ToolError::ArgumentsNotAnObject`] if it is any other value than an object or `null`.
    pub fn parse(json: &str) -> Result<Self, ToolError> {
        if json.trim().is_empty() {
            return Ok(Self(Map::new()));
        }

        match serde_json::from_str(json).map_err(ToolError::InvalidJson)? {
            Value::Object(arguments) => Ok(Self(arguments)),
            Value::Null => Ok(Self(Map::new())),
            _ => Err(ToolError::ArgumentsNotAnObject),
        }
    }

    /// Returns the argument called `name`, converted to `T`.
    ///
    /// An absent argument is treated as `null`.
    ///
    /// # Errors
    ///
    /// Returns [`ToolError::MissingArgument`] if a required argument is absent or `null`, and
    /// [`ToolError::InvalidArgument`] if the value cannot be converted to `T`.
    pub fn get<T: ToolArgument>(&self, name: &str) -> Result<T, ToolError> {
        let value = self.0.get(name).unwrap_or(&Value::Null);

        if value.is_null() && T::REQUIRED {
            return Err(ToolError::MissingArgument {
                name: name.to_string(),
            });
        }

        T::from_json(value).ok_or_else(|| ToolError::InvalidArgument {
            name: name.to_string(),
            expected: T::argument_type(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_booleans_are_accepted_as_strings() {
        let arguments = ToolArguments::parse(r#"{"count": "42", "flag": "true"}"#).unwrap();

        assert_eq!(arguments.get::<i32>("count").unwrap(), 42);
        assert!(arguments.get::<bool>("flag").unwrap());
    }

    #[test]
    fn out_of_range_integer_is_invalid() {
        let arguments = ToolArguments::parse(r#"{"count": 256}"#).unwrap();

        let error = arguments.get::<u8>("count").unwrap_err();

        assert!(matches!(
            error,
            ToolError::InvalidArgument {
                expected: ArgumentType::U8,
                ..
            }
        ));
    }

    #[test]
    fn null_and_absent_arguments_are_none_only_if_optional() {
        let arguments = ToolArguments::parse(r#"{"empty": null}"#).unwrap();

        for name in ["empty", "absent"] {
            assert_eq!(arguments.get::<Option<String>>(name).unwrap(), None);
            assert!(matches!(
                arguments.get::<String>(name),
                Err(ToolError::MissingArgument { .. })
            ));
        }
    }

    #[test]
    fn blank_input_means_no_arguments() {
        let arguments = ToolArguments::parse("  \n").unwrap();

        assert_eq!(arguments.get::<Option<u8>>("count").unwrap(), None);
    }

    #[test]
    fn non_object_input_is_rejected() {
        assert!(matches!(
            ToolArguments::parse("[1]"),
            Err(ToolError::ArgumentsNotAnObject)
        ));
    }
}
