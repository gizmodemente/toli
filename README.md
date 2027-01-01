# toli - A Rust Procedural Macro for Tool Generation
[![Crates.io](https://img.shields.io/crates/v/toli)](https://crates.io/crates/toli)


`toli` is a Rust library designed to simplify the creation of callable tools, particularly useful for integrating with Large Language Models (LLMs) or other systems that require structured function definitions and dynamic invocation. It provides procedural macros `#[tool]` and `#[async_tool]` that automatically generate `Tool` implementations for any annotated function, extracting its description and arguments directly from Rust's doc comments.

## Features

*   **Automatic Tool Definition:** Turn a Rust function (sync or async) into a tool with a single attribute macro.
*   **Doc Comment Parsing:** Descriptions of the function and its arguments come from its doc comments, with defaults built from the `snake_case` names (e.g., `add_values` -> "Add values").
*   **Checked Arguments:** Arguments arrive as JSON and are converted to the types of the function. Bad arguments return a `ToolError` instead of panicking.
*   **Direct Return Types:** `call` returns the value of your function, with its original type. For a function that returns `Result<T, E>`, it returns `T`.
*   **Tools That Can Fail:** A function can return `Result<T, E>`, and its error reaches the caller as a `ToolError`.
*   **Tool Sets:** `ToolSet` registers several tools, describes them to the model and dispatches calls by name.
*   **Several Formats:** Tools can be described for OpenAI, for Claude and for servers of the Model Context Protocol (MCP), or in a format of your own.

## How to Add `toli` to Your Project

Add it to your `Cargo.toml`, together with `serde_json` for the arguments of `ToolSet`. Async tools also need an async runtime such as `tokio`. The minimum supported Rust version is 1.85.

```toml
[dependencies]
toli = "0.6.0"
serde_json = "1.0"
```

## How to Use the `#[tool]` Macro (Synchronous Functions)

Annotate a `fn` with `#[tool]`. The macro generates a unit struct named after the function in `UpperCamelCase` followed by `Tool` (e.g., `add_values` -> `AddValuesTool`), which implements the `toli::IATool` trait.

```rust
use toli::{IATool, ToolError, tool};

/// Adds two numbers.
///
/// Parameters:
/// - first_number: The first number to add.
/// - second_number: The second number to add.
#[tool]
fn add_values(first_number: i64, second_number: i64) -> i64 {
    first_number + second_number
}

fn main() -> Result<(), ToolError> {
    let definition = AddValuesTool.get_description();
    assert_eq!(definition.name, "add_values");
    assert_eq!(definition.description, "Adds two numbers.");

    let arguments = r#"{"first_number": 10, "second_number": 5}"#.to_string();
    let sum: i64 = AddValuesTool.call(arguments)?;
    assert_eq!(sum, 15);
    Ok(())
}
```

## How to Use the `#[async_tool]` Macro (Asynchronous Functions)

Annotate an `async fn` with `#[async_tool]`. The generated struct implements the `toli::IAAsyncTool` trait, whose `call` method is awaited.

```rust
use toli::{IAAsyncTool, ToolError, async_tool};

/// Searches a remote source.
///
/// Parameters:
/// - query: The search query.
/// - limit: Maximum number of results, 10 if omitted.
#[async_tool]
async fn search(query: String, limit: Option<u8>) -> String {
    format!("{} results for {query}", limit.unwrap_or(10))
}

#[tokio::main]
async fn main() -> Result<(), ToolError> {
    let arguments = r#"{"query": "rust"}"#.to_string();
    let result = SearchTool.call(arguments).await?;
    assert_eq!(result, "10 results for rust");
    Ok(())
}
```

### Doc Comment Parsing Rules

The `#[tool]` and `#[async_tool]` macros parse doc comments (`///`) with these rules:

*   **Function Description:** The lines before the `Parameters:` section, outside ignored sections, form the description. Without them, it is built from the function name (e.g., `add_values` -> "Add values").
*   **Argument Descriptions:** Under `Parameters:`, describe each argument on one line as `- argument_name: Description.`, using the exact name of the parameter. Unknown names are ignored, and a parameter that is not listed gets a description built from its name (e.g., `first_number` -> "First number").
*   **Ignored Sections:** `# Examples`, `# Panics`, `# Errors` and `# Safety` are left out, up to a `Parameters:` line or the end of the comment.

### Supported Argument Types

*   Integers: `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`.
*   `f64`, `bool` and `String`.
*   **Arrays:** `Vec<T>`, where `T` is any supported type, so `Vec<Vec<T>>` works too.
*   **Optional Arguments:** `Option<T>`. The function receives `None` if the argument is absent or `null`.

Numbers and booleans are also accepted when the model sends them as strings. To use your own type, implement `toli::ToolArgument` for it and map it to one of the existing `ArgumentType` variants.

## Using the `ToolSet` for Dynamic Tool Management

`ToolSet` holds synchronous and asynchronous tools and calls them by name, which is what you need when an LLM decides which tool to run.

It is generic over a descriptor type that implements `IADescriptor`: the format in which tools are described to the model. Three are included: `toli::open_ai::OpenAIToolDescriptor`, for OpenAI's function calling format, a de facto standard; `toli::claude::ClaudeToolDescriptor`, for Claude; and `toli::mcp::McpToolDescriptor`, for servers of the Model Context Protocol (MCP). Implement `IADescriptor` for your own type if you need another format.

### 1. Register and Dispatch Tools

Register tools with `add_tool` or `add_async_tool`. The values they return must implement `serde::Serialize`. If you return your own type, declare it `pub`, because the generated struct is public.

`dispatch` takes the name of the tool and its arguments as a `serde_json::Value`: either an object, or a string that holds the object, as the OpenAI API sends it. A blank string and `null` mean no arguments. The result is serialized to JSON, so a returned `String` keeps its quotes.

```rust
use serde_json::{Value, json};
use toli::open_ai::OpenAIToolDescriptor;
use toli::{ToolError, ToolSet, async_tool, tool};

#[tool]
fn add_values(first_number: i64, second_number: i64) -> i64 {
    first_number + second_number
}

#[async_tool]
async fn greet(name: String) -> String {
    format!("Hello, {name}")
}

#[tokio::main]
async fn main() -> Result<(), ToolError> {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(AddValuesTool);
    tools.add_async_tool(GreetTool);

    let arguments = json!({"first_number": 10, "second_number": 5});
    let sum = tools.dispatch("add_values".to_string(), arguments).await?;
    assert_eq!(sum, "15");

    let arguments = Value::String(r#"{"name": "Ada"}"#.to_string());
    let greeting = tools.dispatch("greet".to_string(), arguments).await?;
    assert_eq!(greeting, r#""Hello, Ada""#);
    Ok(())
}
```

### 2. Retrieve Tool Descriptors

`get_tools` returns the descriptors of all registered tools, sorted by name. To send them to the OpenAI API, wrap each one in `OpenAIFunctionTool`, which adds the `{"type": "function", "function": ...}` envelope.

```rust
use serde_json::json;
use toli::open_ai::{OpenAIFunctionTool, OpenAIToolDescriptor};
use toli::{ToolSet, tool};

/// Says that the service is up.
#[tool]
fn ping() -> String {
    "pong".to_string()
}

let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
tools.add_tool(PingTool);

let functions: Vec<_> = tools
    .get_tools()
    .into_iter()
    .map(OpenAIFunctionTool::new)
    .collect();

assert_eq!(
    json!(functions),
    json!([{
        "type": "function",
        "function": {"name": "ping", "description": "Says that the service is up."}
    }])
);
```

### 3. Use Tools with Claude

With `ClaudeToolDescriptor`, the descriptors returned by `get_tools` go in the `tools` array of a Messages API request as they are, without an envelope. When Claude answers with `tool_use` blocks, run each one with `dispatch` and build its `tool_result`, adding `is_error` for a `ToolError`.

`toli` does not call the API. Every `tool_use` block needs its `tool_result`, and all of them go in one `user` message, which follows the assistant's `content`, sent back unchanged. The API only accepts tool names of 1 to 128 ASCII letters, digits, `_` and `-`, which `toli` does not check.

```rust
use serde_json::{Value, json};
use toli::claude::ClaudeToolDescriptor;
use toli::{ToolSet, tool};

/// Doubles a number.
#[tool]
fn double(number: i64) -> i64 {
    number * 2
}

/// Runs a `tool_use` block and returns its `tool_result`.
async fn run_tool(tools: &ToolSet<ClaudeToolDescriptor>, tool_use: &Value) -> Value {
    let id = &tool_use["id"];
    let name = tool_use["name"].as_str().unwrap_or_default().to_string();
    match tools.dispatch(name, tool_use["input"].clone()).await {
        Ok(content) => json!({"type": "tool_result", "tool_use_id": id, "content": content}),
        Err(error) => json!({
            "type": "tool_result",
            "tool_use_id": id,
            "content": error.to_string(),
            "is_error": true
        }),
    }
}

#[tokio::main]
async fn main() {
    let mut tools: ToolSet<ClaudeToolDescriptor> = ToolSet::new();
    tools.add_tool(DoubleTool);

    assert_eq!(
        json!(tools.get_tools()),
        json!([{
            "name": "double",
            "description": "Doubles a number.",
            "input_schema": {
                "type": "object",
                "properties": {"number": {"type": "integer", "description": "Number"}},
                "required": ["number"]
            }
        }])
    );

    // Two `tool_use` blocks from the `content` of a response. Skip blocks of other types.
    let first = json!({"type": "tool_use", "id": "toolu_1", "name": "double", "input": {"number": 21}});
    let second = json!({"type": "tool_use", "id": "toolu_2", "name": "missing", "input": {}});

    let message = json!({
        "role": "user",
        "content": [run_tool(&tools, &first).await, run_tool(&tools, &second).await]
    });

    assert_eq!(
        message["content"],
        json!([
            {"type": "tool_result", "tool_use_id": "toolu_1", "content": "42"},
            {
                "type": "tool_result",
                "tool_use_id": "toolu_2",
                "content": "unknown tool `missing`",
                "is_error": true
            }
        ])
    );
}
```

### 4. Describe Tools for an MCP Server

With `McpToolDescriptor`, the descriptors returned by `get_tools` go in the `tools` array of a `tools/list` result as they are. Run each `tools/call` request with `dispatch`, and report a `ToolError` as a result with `isError`, so that the model can react to it.

`toli` does not implement the protocol or its transports. [`toli_mcp`](https://github.com/gizmodemente/toli_mcp) does: it serves a `ToolSet` to AI agents over stdio or HTTP. You can also use the descriptors with another MCP server library. Tool names should have 1 to 128 ASCII letters, digits, `_`, `-` and `.`, which `toli` does not check.

```rust
use serde_json::json;
use toli::mcp::McpToolDescriptor;
use toli::{ToolSet, tool};

/// Doubles a number.
#[tool]
fn double(number: i64) -> i64 {
    number * 2
}

let mut tools: ToolSet<McpToolDescriptor> = ToolSet::new();
tools.add_tool(DoubleTool);

assert_eq!(
    json!({"tools": tools.get_tools()}),
    json!({
        "tools": [{
            "name": "double",
            "description": "Doubles a number.",
            "inputSchema": {
                "type": "object",
                "properties": {"number": {"type": "integer", "description": "Number"}},
                "required": ["number"]
            }
        }]
    })
);
```

## Error Handling

`call` and `dispatch` return a `ToolError` when the tool is unknown, the arguments are rejected, your function returns an error or the result cannot be serialized. The model can often correct its call, so send the error text back to it as the result of the tool. Build the JSON with `serde_json::json!`, which escapes the text.

```rust
use serde_json::json;
use toli::ToolSet;
use toli::open_ai::OpenAIToolDescriptor;

#[tokio::main]
async fn main() {
    let tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();

    let output = match tools.dispatch("missing".to_string(), json!({})).await {
        Ok(result) => result,
        Err(error) => json!({"error": error.to_string()}).to_string(),
    };

    assert_eq!(output, r#"{"error":"unknown tool `missing`"}"#);
}
```

### Tools That Can Fail

A tool can return `Result<T, E>`. The value of the tool is then `T`, and the error becomes `ToolError::ToolFailed`. `E` can be `String`, `&'static str`, any error type that is `Send + Sync + 'static`, or `anyhow::Error`.

```rust
use serde_json::json;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{ToolSet, tool};

#[tool]
fn divide(dividend: i64, divisor: i64) -> Result<i64, String> {
    dividend
        .checked_div(divisor)
        .ok_or_else(|| format!("cannot divide {dividend} by {divisor}"))
}

#[tokio::main]
async fn main() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(DivideTool);

    let arguments = json!({"dividend": 1, "divisor": 0});
    let result = tools.dispatch("divide".to_string(), arguments).await;

    assert_eq!(
        result.map_err(|error| error.to_string()),
        Err("the tool failed: cannot divide 1 by 0".to_string())
    );
}
```

**Limitation:** the macros only see the name of the return type, so they treat any `Result<T, ...>` as the standard `Result`, such as `Result<T, E>` or `std::io::Result<T>`:

*   Your own generic type named `Result`, different from the standard one, does not compile as the return type of a tool. Rename it.
*   An alias named `Result` must have the type of the `Ok` value as its first parameter.
*   An alias with another name is not recognized: the whole `Result` is the value of the tool, and its error arrives as a successful result.

The message of your error reaches the model and may reach your logs, so do not put secrets or private data in it.

Panics inside your own function are not caught.

## License

This project is licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.