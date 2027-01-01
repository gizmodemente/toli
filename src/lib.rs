//! # Toli
//!
//! `toli` is a library that provides the necessary abstractions to define and manage tools
//! that can be used by Artificial Intelligence (AI) language models.
//! It facilitates the creation of tools with typed arguments and descriptions,
//! allowing AI models to interact with external functions in a structured manner.
//!
//! - [`tool`] and [`async_tool`] turn a function into a tool. It can return a `Result`.
//! - [`ToolSet`] registers tools, describes them to the model and dispatches calls by name.
//! - [`open_ai`], [`claude`] and [`mcp`] hold the formats in which tools are described.
//! - [`ToolError`] is the error of a call that cannot be completed.
//!
//! The [README](https://github.com/gizmodemente/toli#readme) explains each part with examples.

mod argument;
pub mod claude;
mod error;
mod json_schema;
pub mod mcp;
pub mod open_ai;
pub mod tool_set;

use std::collections::HashMap;

/// Compiles the examples of the README as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// Re-exports the types used to read the arguments of a tool call.
pub use crate::argument::{ToolArgument, ToolArguments};
/// Re-exports the error returned when a tool call cannot be completed.
pub use crate::error::ToolError;
/// Re-exports `ToolSet` for managing collections of AI tools and `IADescriptor` for tool descriptions.
pub use crate::tool_set::{IADescriptor, ToolSet};
/// Re-exports the `async_trait` macro for defining async traits.
#[doc(hidden)]
pub use async_trait::async_trait;
/// Re-exports the `async_tool` macro for defining asynchronous AI tools.
pub use macro_toli::async_tool;
/// Re-exports the `tool` macro for defining synchronous AI tools.
pub use macro_toli::tool;

/// Trait that defines the interface for an AI tool.
///
/// Any type implementing this trait can be considered a tool
/// that an AI model can invoke.
pub trait IATool {
    /// The type of the value that the tool returns: `T` if the wrapped function returns
    /// `Result<T, E>`, otherwise its return type.
    type OriginalReturnType;

    /// Executes the tool's logic with the provided arguments.
    ///
    /// The arguments are provided as a JSON `String` holding an object whose keys are
    /// argument names. Each value is converted with [`ToolArgument`] before invoking
    /// the original function. Blank text and `null` mean that there are no arguments.
    ///
    /// # Arguments
    /// * `json_string_args` - A JSON `String` containing the arguments for the tool.
    ///
    /// # Returns
    /// The result of the original function, or its `Ok` value if it returns a `Result`.
    ///
    /// # Errors
    /// Returns a [`ToolError`] if the arguments are not a valid JSON object, a required
    /// argument is missing or `null`, or a value cannot be converted to its expected type.
    /// Returns [`ToolError::ToolFailed`] if the original function returns an error.
    fn call(&self, json_string_args: String) -> Result<Self::OriginalReturnType, ToolError>;

    /// Retrieves the structured definition of the tool.
    ///
    /// This definition includes the tool's name, description, and expected arguments,
    /// allowing AI models to understand how to use it.
    ///
    /// # Returns
    /// An `IAToolDefinition` instance describing the tool.
    fn get_description(&self) -> IAToolDefinition;
}

/// Trait that defines the interface for an asynchronous AI tool.
///
/// Any type implementing this trait can be considered an async tool
/// that an AI model can invoke.
#[async_trait]
pub trait IAAsyncTool {
    /// The type of the value that the tool returns: `T` if the wrapped async function returns
    /// `Result<T, E>`, otherwise its return type.
    type OriginalReturnType: Send;

    /// Executes the async tool's logic with the provided arguments.
    ///
    /// The arguments are provided as a JSON `String` holding an object whose keys are
    /// argument names. Each value is converted with [`ToolArgument`] before invoking
    /// the original async function. Blank text and `null` mean that there are no arguments.
    ///
    /// # Arguments
    /// * `json_string_args` - A JSON `String` containing the arguments for the tool.
    ///
    /// # Returns
    /// The result of the original async function, or its `Ok` value if it returns a `Result`.
    ///
    /// # Errors
    /// Returns a [`ToolError`] if the arguments are not a valid JSON object, a required
    /// argument is missing or `null`, or a value cannot be converted to its expected type.
    /// Returns [`ToolError::ToolFailed`] if the original function returns an error.
    async fn call(&self, json_string_args: String) -> Result<Self::OriginalReturnType, ToolError>;

    /// Retrieves the structured definition of the tool.
    ///
    /// This definition includes the tool's name, description, and expected arguments,
    /// allowing AI models to understand how to use it.
    ///
    /// # Returns
    /// An `IAToolDefinition` instance describing the tool.
    fn get_description(&self) -> IAToolDefinition;
}

/// Defines the structured metadata for an AI tool.
///
/// This structure provides essential information about a tool, including its unique identifier,
/// a human-readable description, and a detailed specification of its arguments.
/// AI models use this definition to understand the tool's capabilities and how to invoke it correctly.
#[derive(Debug)]
pub struct IAToolDefinition {
    /// The unique name of the tool.
    pub name: String,
    /// A detailed description of the tool's purpose.
    pub description: String,
    /// A `HashMap` describing the arguments the tool accepts,
    /// where the key is the argument name and the value is its definition.
    pub arguments: HashMap<String, IAArgument>,
}

/// Defines the properties of an individual argument for an AI tool.
///
/// This structure specifies the `name`, `description`, expected `arg_type`,
/// and `required` status of a single argument.
/// It helps AI models understand what data to provide for each argument when calling a tool.
#[derive(Debug)]
pub struct IAArgument {
    /// The name of the argument.
    pub name: String,
    /// A description of what the argument represents.
    pub description: String,
    /// The type of data expected for the argument.
    pub arg_type: ArgumentType,
    /// Whether the argument is required (`true`) or optional (`false`).
    /// Optional arguments can be omitted from the JSON input or provided as `null`.
    pub required: bool,
}

/// Enumerates the supported data types for AI tool arguments.
///
/// This enum represents the various primitive types (integers, text, boolean, float)
/// and a vector type (`Vec`) that AI tools can accept as input.
/// The `Vec` variant allows for specifying homogeneous lists of other `ArgumentType`s.
#[derive(Debug, PartialEq)]
pub enum ArgumentType {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    Text,
    Boolean,
    Float,
    Vec(Box<ArgumentType>),
}
