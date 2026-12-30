//! `ToolSet::dispatch` with synchronous and asynchronous tools.

use serde_json::{Value, json};
use std::collections::HashMap;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{ToolError, ToolSet, async_tool, tool};

#[tool]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[async_tool]
pub async fn greet(name: String) -> String {
    format!("hello {name}")
}

#[tool]
pub fn version() -> u8 {
    5
}

#[async_tool]
pub async fn ping() -> String {
    "pong".to_string()
}

/// JSON object keys must be strings, so a map with tuple keys cannot be serialized.
#[tool]
pub fn grid() -> HashMap<(i32, i32), i32> {
    HashMap::from([((0, 0), 1)])
}

#[async_tool]
pub async fn async_grid() -> HashMap<(i32, i32), i32> {
    HashMap::from([((0, 0), 1)])
}

#[tool]
pub fn echo(x: f64) -> f64 {
    x
}

mod sync_source {
    #[toli::tool]
    pub fn source() -> String {
        "sync".to_string()
    }
}

mod async_source {
    #[toli::async_tool]
    pub async fn source() -> String {
        "async".to_string()
    }
}

fn tool_set() -> ToolSet<OpenAIToolDescriptor> {
    let mut tools = ToolSet::new();
    tools.add_tool(AddTool);
    tools.add_async_tool(GreetTool);
    tools.add_tool(VersionTool);
    tools.add_async_tool(PingTool);
    tools.add_tool(GridTool);
    tools.add_async_tool(AsyncGridTool);
    tools
}

async fn dispatch(name: &str, arguments: Value) -> Result<String, ToolError> {
    tool_set().dispatch(name.to_string(), arguments).await
}

#[tokio::test]
async fn sync_tool_accepts_object_arguments() {
    let result = dispatch("add", json!({"a": 2, "b": 3})).await;

    assert_eq!(result.unwrap(), "5");
}

#[tokio::test]
async fn async_tool_accepts_object_arguments() {
    let result = dispatch("greet", json!({"name": "Ada"})).await;

    assert_eq!(result.unwrap(), r#""hello Ada""#);
}

#[tokio::test]
async fn sync_tool_accepts_object_encoded_as_string() {
    let result = dispatch("add", json!(r#"{"a": 2, "b": 3}"#)).await;

    assert_eq!(result.unwrap(), "5");
}

#[tokio::test]
async fn async_tool_accepts_object_encoded_as_string() {
    let result = dispatch("greet", json!(r#"{"name": "Ada"}"#)).await;

    assert_eq!(result.unwrap(), r#""hello Ada""#);
}

#[tokio::test]
async fn sync_tool_without_parameters_accepts_empty_string_and_null() {
    for arguments in [json!(""), Value::Null] {
        let result = dispatch("version", arguments).await;

        assert_eq!(result.unwrap(), "5");
    }
}

#[tokio::test]
async fn async_tool_without_parameters_accepts_empty_string_and_null() {
    for arguments in [json!(""), Value::Null] {
        let result = dispatch("ping", arguments).await;

        assert_eq!(result.unwrap(), r#""pong""#);
    }
}

#[tokio::test]
async fn sync_tool_reports_argument_errors() {
    let error = dispatch("add", json!({"a": 2})).await.unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "b"));
}

#[tokio::test]
async fn async_tool_reports_argument_errors() {
    let error = dispatch("greet", json!({"name": 1})).await.unwrap_err();

    assert!(matches!(error, ToolError::InvalidArgument { name, .. } if name == "name"));
}

#[tokio::test]
async fn rejects_string_with_invalid_json() {
    let error = dispatch("add", json!("{")).await.unwrap_err();

    assert!(matches!(error, ToolError::InvalidJson(_)));
}

#[tokio::test]
async fn rejects_arguments_that_are_not_an_object() {
    for arguments in [json!([2, 3]), json!(2), json!("[2, 3]")] {
        let error = dispatch("add", arguments).await.unwrap_err();

        assert!(matches!(error, ToolError::ArgumentsNotAnObject));
    }
}

#[tokio::test]
async fn reports_unknown_tool_by_name() {
    let error = dispatch("subtract", json!({})).await.unwrap_err();

    assert!(matches!(error, ToolError::UnknownTool { name } if name == "subtract"));
}

#[tokio::test]
async fn reports_sync_result_that_cannot_be_serialized() {
    let error = dispatch("grid", json!({})).await.unwrap_err();

    assert!(matches!(error, ToolError::SerializeResult(_)));
}

#[tokio::test]
async fn reports_async_result_that_cannot_be_serialized() {
    let error = dispatch("async_grid", json!({})).await.unwrap_err();

    assert!(matches!(error, ToolError::SerializeResult(_)));
}

#[tokio::test]
async fn float_argument_keeps_every_digit() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(EchoTool);

    let result = tools
        .dispatch("echo".to_string(), json!({"x": 117.50200594724117}))
        .await;

    assert_eq!(result.unwrap(), "117.50200594724117");
}

#[tokio::test]
async fn async_tool_replaces_sync_tool_with_the_same_name() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(sync_source::SourceTool);
    tools.add_async_tool(async_source::SourceTool);

    let result = tools.dispatch("source".to_string(), Value::Null).await;

    assert_eq!(result.unwrap(), r#""async""#);
    assert_eq!(tools.get_tools().len(), 1);
}

#[tokio::test]
async fn sync_tool_replaces_async_tool_with_the_same_name() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_async_tool(async_source::SourceTool);
    tools.add_tool(sync_source::SourceTool);

    let result = tools.dispatch("source".to_string(), Value::Null).await;

    assert_eq!(result.unwrap(), r#""sync""#);
    assert_eq!(tools.get_tools().len(), 1);
}
