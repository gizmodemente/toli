//! Errors reported when a tool call cannot be completed.

use crate::ArgumentType;
use std::error::Error;
use std::fmt;

/// Error returned when a tool call cannot be completed.
///
/// Messages never include argument values. [`ToolError::UnknownTool`] includes the requested
/// tool name. The message of [`ToolError::ToolFailed`] is the exception, as the author of the
/// tool writes it: it reaches the model and may reach logs, so it must not hold secrets or
/// private data.
#[derive(Debug)]
#[non_exhaustive]
pub enum ToolError {
    /// The arguments are not valid JSON.
    InvalidJson(serde_json::Error),
    /// The arguments are valid JSON but not a JSON object.
    ArgumentsNotAnObject,
    /// A required argument is absent or `null`.
    MissingArgument {
        /// Name of the missing argument.
        name: String,
    },
    /// An argument cannot be converted to its expected type.
    InvalidArgument {
        /// Name of the rejected argument.
        name: String,
        /// Type the tool expects for this argument.
        expected: ArgumentType,
    },
    /// No tool is registered under the requested name.
    UnknownTool {
        /// Requested tool name.
        name: String,
    },
    /// The result of a tool cannot be serialized to JSON.
    SerializeResult(serde_json::Error),
    /// The function of the tool returned an error.
    ///
    /// The message already includes the message of this error, so [`Error::source`] returns
    /// its source instead. Use this field to access or downcast the original error.
    ToolFailed(Box<dyn Error + Send + Sync>),
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(_) => write!(f, "tool arguments are not valid json"),
            Self::ArgumentsNotAnObject => write!(f, "tool arguments are not a json object"),
            Self::MissingArgument { name } => write!(f, "missing required argument `{name}`"),
            Self::InvalidArgument { name, expected } => write!(
                f,
                "invalid argument `{name}`: expected {}",
                type_name(expected)
            ),
            Self::UnknownTool { name } => write!(f, "unknown tool `{name}`"),
            Self::SerializeResult(_) => write!(f, "failed to serialize the tool result"),
            Self::ToolFailed(error) => write!(f, "the tool failed: {error}"),
        }
    }
}

impl Error for ToolError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidJson(source) | Self::SerializeResult(source) => Some(source),
            Self::ToolFailed(error) => error.source(),
            Self::ArgumentsNotAnObject
            | Self::MissingArgument { .. }
            | Self::InvalidArgument { .. }
            | Self::UnknownTool { .. } => None,
        }
    }
}

fn type_name(argument_type: &ArgumentType) -> String {
    let name = match argument_type {
        ArgumentType::I8 => "i8",
        ArgumentType::U8 => "u8",
        ArgumentType::I16 => "i16",
        ArgumentType::U16 => "u16",
        ArgumentType::I32 => "i32",
        ArgumentType::U32 => "u32",
        ArgumentType::I64 => "i64",
        ArgumentType::U64 => "u64",
        ArgumentType::Text => "string",
        ArgumentType::Boolean => "boolean",
        ArgumentType::Float => "number",
        ArgumentType::Vec(inner) => return format!("array of {}", type_name(inner)),
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json_error() -> serde_json::Error {
        serde_json::from_str::<serde_json::Value>("{").unwrap_err()
    }

    #[test]
    fn every_variant_has_its_message() {
        let cases = [
            (
                ToolError::InvalidJson(json_error()),
                "tool arguments are not valid json",
            ),
            (
                ToolError::ArgumentsNotAnObject,
                "tool arguments are not a json object",
            ),
            (
                ToolError::MissingArgument { name: "id".into() },
                "missing required argument `id`",
            ),
            (
                ToolError::InvalidArgument {
                    name: "id".into(),
                    expected: ArgumentType::U8,
                },
                "invalid argument `id`: expected u8",
            ),
            (
                ToolError::UnknownTool { name: "add".into() },
                "unknown tool `add`",
            ),
            (
                ToolError::SerializeResult(json_error()),
                "failed to serialize the tool result",
            ),
            (
                ToolError::ToolFailed("user not found".into()),
                "the tool failed: user not found",
            ),
        ];

        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn every_argument_type_has_its_name() {
        let cases = [
            (ArgumentType::I8, "i8"),
            (ArgumentType::U8, "u8"),
            (ArgumentType::I16, "i16"),
            (ArgumentType::U16, "u16"),
            (ArgumentType::I32, "i32"),
            (ArgumentType::U32, "u32"),
            (ArgumentType::I64, "i64"),
            (ArgumentType::U64, "u64"),
            (ArgumentType::Text, "string"),
            (ArgumentType::Boolean, "boolean"),
            (ArgumentType::Float, "number"),
            (ArgumentType::Vec(Box::new(ArgumentType::U8)), "array of u8"),
        ];

        for (argument_type, name) in cases {
            assert_eq!(type_name(&argument_type), name);
        }
    }

    #[test]
    fn json_errors_keep_their_source() {
        let errors = [
            ToolError::InvalidJson(json_error()),
            ToolError::SerializeResult(json_error()),
        ];

        for error in errors {
            assert!(error.source().is_some(), "{error:?}");
        }
    }

    #[test]
    fn tool_failures_expose_the_source_of_the_inner_error() {
        let inner = ToolError::InvalidJson(json_error());
        let error = ToolError::ToolFailed(Box::new(inner));

        let source = error.source().expect("the inner error has a source");

        assert!(source.is::<serde_json::Error>(), "{source:?}");
    }

    #[test]
    fn other_errors_have_no_source() {
        let errors = [
            ToolError::ArgumentsNotAnObject,
            ToolError::MissingArgument { name: "id".into() },
            ToolError::InvalidArgument {
                name: "id".into(),
                expected: ArgumentType::U8,
            },
            ToolError::UnknownTool { name: "add".into() },
            ToolError::ToolFailed("user not found".into()),
        ];

        for error in errors {
            assert!(error.source().is_none(), "{error:?}");
        }
    }
}
