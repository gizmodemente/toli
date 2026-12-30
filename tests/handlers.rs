//! The functions of `toli::tool_set` that build handlers, used without a `ToolSet`.

use serde_json::json;
use std::collections::HashMap;
use toli::tool_set::{create_async_tool_handler, create_tool_handler, serialize_tool_result};
use toli::{ToolError, async_tool, tool};

#[tool]
pub fn increment(value: u8) -> u16 {
    u16::from(value) + 1
}

#[async_tool]
pub async fn decrement(value: u8) -> i16 {
    i16::from(value) - 1
}

#[test]
fn sync_handler_is_named_after_the_tool() {
    let (name, _) = create_tool_handler(IncrementTool);

    assert_eq!(name, "increment");
}

#[test]
fn sync_handler_returns_the_serialized_result() {
    let (_, handler) = create_tool_handler(IncrementTool);

    assert_eq!(handler(json!({"value": 1})).unwrap(), "2");
}

#[test]
fn sync_handler_returns_the_error_of_the_call() {
    let (_, handler) = create_tool_handler(IncrementTool);

    let error = handler(json!({})).unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "value"));
}

#[test]
fn async_handler_is_named_after_the_tool() {
    let (name, _) = create_async_tool_handler(DecrementTool);

    assert_eq!(name, "decrement");
}

#[tokio::test]
async fn async_handler_returns_the_serialized_result() {
    let (_, handler) = create_async_tool_handler(DecrementTool);

    assert_eq!(handler(json!({"value": 1})).await.unwrap(), "0");
}

#[tokio::test]
async fn async_handler_returns_the_error_of_the_call() {
    let (_, handler) = create_async_tool_handler(DecrementTool);

    let error = handler(json!({})).await.unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "value"));
}

#[test]
fn serializes_a_value_to_json() {
    assert_eq!(serialize_tool_result(vec!["a"]).unwrap(), r#"["a"]"#);
}

#[test]
fn reports_a_value_that_cannot_be_serialized() {
    // JSON object keys must be strings.
    let map = HashMap::from([((0, 0), 1)]);

    let error = serialize_tool_result(map).unwrap_err();

    assert!(matches!(error, ToolError::SerializeResult(_)));
}
