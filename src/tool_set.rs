//! Registration, description and dispatch of tools.

use crate::{IAAsyncTool, IATool, IAToolDefinition, ToolError};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// A type alias for a boxed closure that handles a synchronous tool call.
///
/// The closure takes the arguments as a `serde_json::Value`, either an object or a string
/// that contains the JSON object, and returns the serialized result of the tool or a
/// [`ToolError`].
pub type ToolHandler = Box<dyn Fn(Value) -> Result<String, ToolError> + Send + Sync + 'static>;

/// A type alias for a boxed closure that handles an asynchronous tool call.
///
/// The closure takes the same arguments as a [`ToolHandler`] and returns a future
/// which resolves to the serialized result of the tool or a [`ToolError`].
pub type AsyncToolHandler = Box<
    dyn Fn(Value) -> Pin<Box<dyn Future<Output = Result<String, ToolError>> + Send>>
        + Send
        + Sync
        + 'static,
>;

/// Serializes a tool's result into a JSON string.
///
/// # Arguments
/// * `result` - The value to be serialized, must implement `serde::Serialize`.
///
/// # Errors
/// Returns [`ToolError::SerializeResult`] if the value cannot be serialized.
pub fn serialize_tool_result<T: Serialize>(result: T) -> Result<String, ToolError> {
    serde_json::to_string(&result).map_err(ToolError::SerializeResult)
}

/// Returns the JSON text of the arguments. Some APIs, such as OpenAI's, send them
/// already encoded as a string.
fn arguments_to_json(arguments: Value) -> String {
    match arguments {
        Value::String(json) => json,
        other => other.to_string(),
    }
}

/// Creates a `ToolHandler` for a given synchronous tool type.
///
/// This function abstracts the creation of the closure that will call a specific tool
/// and serialize its result.
///
/// # Type Parameters
/// * `T` - The type of the tool. It must implement `IATool` and have a `'static` lifetime.
///   Its original return type (`T::OriginalReturnType`) must also implement `serde::Serialize`.
///
/// # Arguments
/// * `tool_instance` - An instance of the tool `T`. This instance will be moved into the handler closure.
///
/// # Returns
/// A tuple containing the tool's name (`String`) and its `ToolHandler`.
pub fn create_tool_handler<T>(tool_instance: T) -> (String, ToolHandler)
where
    T: IATool + 'static + Send + Sync,
    T::OriginalReturnType: Serialize,
{
    let name = tool_instance.get_description().name.clone();

    let handler = Box::new(move |args: Value| {
        let result = tool_instance.call(arguments_to_json(args))?;
        serialize_tool_result(result)
    });

    (name, handler)
}

/// Creates an `AsyncToolHandler` for a given asynchronous tool type.
///
/// This function abstracts the creation of the closure that will call a specific async tool
/// and serialize its result.
///
/// # Type Parameters
/// * `T` - The type of the async tool. It must implement `IAAsyncTool` and have a `'static` lifetime.
///   Its original return type (`T::OriginalReturnType`) must also implement `serde::Serialize`.
///
/// # Arguments
/// * `tool_instance` - An instance of the async tool `T`. This instance will be moved into the handler closure.
///
/// # Returns
/// A tuple containing the tool's name (`String`) and its `AsyncToolHandler`.
pub fn create_async_tool_handler<T>(tool_instance: T) -> (String, AsyncToolHandler)
where
    T: IAAsyncTool + 'static + Send + Sync,
    T::OriginalReturnType: Serialize,
{
    let name = tool_instance.get_description().name.clone();
    let tool = Arc::new(tool_instance);

    let handler: AsyncToolHandler = Box::new(move |args: Value| {
        let tool = Arc::clone(&tool);
        Box::pin(async move {
            let result = tool.call(arguments_to_json(args)).await?;
            serialize_tool_result(result)
        })
    });

    (name, handler)
}

pub trait IADescriptor: Serialize + Send + Sync + 'static + Clone {
    fn from_ai_tool_definition(definition: IAToolDefinition) -> Self;
}

/// `ToolSet` manages a collection of both synchronous and asynchronous callable tools.
///
/// It stores `ToolHandler` and `AsyncToolHandler` closures in separate `HashMap`s,
/// allowing dynamic dispatch of tool calls based on their names and execution type.
pub struct ToolSet<D: IADescriptor> {
    tool_descriptors: BTreeMap<String, D>,
    sync_handlers: HashMap<String, ToolHandler>,
    async_handlers: HashMap<String, AsyncToolHandler>,
}

impl<D: IADescriptor> Default for ToolSet<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D: IADescriptor> ToolSet<D> {
    /// Creates a new, empty `ToolSet`.
    pub fn new() -> Self {
        ToolSet {
            tool_descriptors: BTreeMap::new(),
            sync_handlers: HashMap::new(),
            async_handlers: HashMap::new(),
        }
    }

    /// Adds a new synchronous tool to the `ToolSet`.
    ///
    /// It replaces any earlier tool, synchronous or asynchronous, registered under the
    /// same name.
    ///
    /// # Arguments
    /// * `tool_instance` - An instance of the synchronous tool.
    pub fn add_tool<T>(&mut self, tool_instance: T)
    where
        T: IATool + 'static + Send + Sync,
        T::OriginalReturnType: Serialize,
    {
        let definition = tool_instance.get_description();
        let (name, handler) = create_tool_handler(tool_instance);
        self.async_handlers.remove(&name);
        self.sync_handlers.insert(name.clone(), handler);
        self.tool_descriptors
            .insert(name, D::from_ai_tool_definition(definition));
    }

    /// Adds a new asynchronous tool to the `ToolSet`.
    ///
    /// It replaces any earlier tool, synchronous or asynchronous, registered under the
    /// same name.
    ///
    /// # Arguments
    /// * `tool_instance` - An instance of the asynchronous tool.
    pub fn add_async_tool<T>(&mut self, tool_instance: T)
    where
        T: IAAsyncTool + 'static + Send + Sync,
        T::OriginalReturnType: Serialize,
    {
        let definition = tool_instance.get_description();
        let (name, handler) = create_async_tool_handler(tool_instance);
        self.sync_handlers.remove(&name);
        self.async_handlers.insert(name.clone(), handler);
        self.tool_descriptors
            .insert(name, D::from_ai_tool_definition(definition));
    }

    /// Dispatches a tool call by its name and arguments.
    ///
    /// It first looks up a synchronous handler, and if not found,
    /// then looks for an asynchronous handler.
    ///
    /// # Arguments
    /// * `function_name` - The name of the tool to call.
    /// * `args` - The arguments for the tool, as a `serde_json::Value` that is either an
    ///   object or a string that contains the JSON object.
    ///
    /// # Returns
    /// The serialized result of the tool.
    ///
    /// # Errors
    /// Returns [`ToolError::UnknownTool`] if no tool is registered under `function_name`,
    /// and the [`ToolError`] of the call if the arguments are rejected, the function of the tool
    /// returns an error or the result cannot be serialized.
    pub async fn dispatch(&self, function_name: String, args: Value) -> Result<String, ToolError> {
        if let Some(handler) = self.sync_handlers.get(&function_name) {
            // Found a synchronous handler
            handler(args)
        } else if let Some(handler) = self.async_handlers.get(&function_name) {
            // Found an asynchronous handler
            handler(args).await
        } else {
            Err(ToolError::UnknownTool {
                name: function_name,
            })
        }
    }

    /// Retrieves all stored tool descriptors, sorted by tool name.
    pub fn get_tools(&self) -> Vec<D> {
        self.tool_descriptors.values().cloned().collect()
    }
}
