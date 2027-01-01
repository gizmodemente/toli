//! Asynchronous tools built from functions that return a `Result`.

use serde_json::{Value, json};
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{IAAsyncTool, ToolError, ToolSet, async_tool};

#[async_tool]
pub async fn divide(dividend: i64, divisor: i64) -> Result<i64, String> {
    dividend
        .checked_div(divisor)
        .ok_or_else(|| format!("cannot divide {dividend} by {divisor}"))
}

#[async_tool]
pub async fn static_message() -> Result<i64, &'static str> {
    Err("nothing to read")
}

#[async_tool]
pub async fn read_file() -> std::io::Result<String> {
    Err(std::io::Error::other("disk unplugged"))
}

/// A custom error with a source.
#[derive(Debug)]
struct BadPort {
    source: ParseIntError,
}

impl fmt::Display for BadPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad port")
    }
}

impl Error for BadPort {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

mod custom {
    use super::BadPort;

    #[toli::async_tool]
    pub async fn parse_port(port: String) -> Result<u16, BadPort> {
        port.parse().map_err(|source| BadPort { source })
    }
}

#[async_tool]
pub async fn boxed_failure() -> Result<i64, Box<dyn Error + Send + Sync>> {
    Err("already boxed".into())
}

#[async_tool]
pub async fn qualified() -> std::result::Result<i64, String> {
    Ok(7)
}

#[async_tool]
pub async fn save() -> Result<(), String> {
    Ok(())
}

type Outcome = Result<i64, String>;

#[async_tool]
pub async fn aliased() -> Outcome {
    Err("kept as a value".to_string())
}

#[async_tool]
pub async fn never_runs(count: u8) -> Result<u8, String> {
    panic!("the function must not run with rejected arguments, but received {count}")
}

#[async_tool]
pub async fn numbers() -> Result<Vec<i64>, String> {
    Ok(vec![1, 2])
}

mod function_named_error {
    #[toli::async_tool]
    pub async fn error() -> Result<i64, String> {
        Err("from a function named error".to_string())
    }
}

#[async_tool]
pub async fn report(error: String) -> Result<String, String> {
    Err(error)
}

async fn dispatch<T>(tool: T, arguments: Value) -> Result<String, ToolError>
where
    T: IAAsyncTool + Send + Sync + 'static,
    T::OriginalReturnType: serde::Serialize,
{
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    let name = tool.get_description().name;
    tools.add_async_tool(tool);
    tools.dispatch(name, arguments).await
}

fn failure_message(error: ToolError) -> String {
    assert!(matches!(error, ToolError::ToolFailed(_)), "{error:?}");
    error.to_string()
}

#[tokio::test]
async fn call_returns_the_plain_ok_value() {
    let result = DivideTool
        .call(r#"{"dividend": 10, "divisor": 2}"#.to_string())
        .await;

    let value: i64 = result.unwrap();
    assert_eq!(value, 5);
}

#[tokio::test]
async fn dispatch_serializes_the_plain_ok_value() {
    let result = dispatch(DivideTool, json!({"dividend": 10, "divisor": 2})).await;

    assert_eq!(result.unwrap(), "5");
}

#[tokio::test]
async fn call_reports_the_error_as_a_tool_failure() {
    let result = DivideTool
        .call(r#"{"dividend": 1, "divisor": 0}"#.to_string())
        .await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: cannot divide 1 by 0");
}

#[tokio::test]
async fn dispatch_reports_the_error_as_a_tool_failure() {
    let result = dispatch(DivideTool, json!({"dividend": 1, "divisor": 0})).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: cannot divide 1 by 0");
}

#[tokio::test]
async fn static_str_can_be_the_error_type() {
    let result = StaticMessageTool.call("{}".to_string()).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: nothing to read");
}

#[tokio::test]
async fn io_result_reports_its_error() {
    let result = ReadFileTool.call("{}".to_string()).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: disk unplugged");
}

#[tokio::test]
async fn custom_error_can_be_downcast() {
    let result = custom::ParsePortTool
        .call(r#"{"port": "x"}"#.to_string())
        .await;

    let Err(ToolError::ToolFailed(error)) = result else {
        panic!("expected a tool failure, got {result:?}");
    };
    assert!(error.is::<BadPort>(), "{error:?}");
}

#[tokio::test]
async fn source_of_the_failure_is_the_source_of_the_custom_error() {
    let result = custom::ParsePortTool
        .call(r#"{"port": "x"}"#.to_string())
        .await;

    let error = result.unwrap_err();
    let source = error.source().expect("BadPort has a source");
    assert!(source.is::<ParseIntError>(), "{source:?}");
}

#[tokio::test]
async fn boxed_error_can_be_the_error_type() {
    let result = BoxedFailureTool.call("{}".to_string()).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: already boxed");
}

#[tokio::test]
async fn fully_qualified_result_returns_the_ok_value() {
    let result = QualifiedTool.call("{}".to_string()).await;

    assert_eq!(result.unwrap(), 7);
}

#[tokio::test]
async fn unit_success_is_dispatched_as_null() {
    let result = dispatch(SaveTool, Value::Null).await;

    assert_eq!(result.unwrap(), "null");
}

#[tokio::test]
async fn alias_with_another_name_serializes_err_as_a_successful_value() {
    let result = dispatch(AliasedTool, Value::Null).await;

    assert_eq!(result.unwrap(), r#"{"Err":"kept as a value"}"#);
}

#[tokio::test]
async fn missing_argument_is_not_a_tool_failure() {
    let error = NeverRunsTool.call("{}".to_string()).await.unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "count"));
}

#[tokio::test]
async fn invalid_argument_is_not_a_tool_failure() {
    let result = NeverRunsTool.call(r#"{"count": -1}"#.to_string()).await;

    let error = result.unwrap_err();
    assert!(matches!(error, ToolError::InvalidArgument { name, .. } if name == "count"));
}

#[tokio::test]
async fn vector_ok_value_is_serialized_as_an_array() {
    let result = dispatch(NumbersTool, Value::Null).await;

    assert_eq!(result.unwrap(), "[1,2]");
}

#[tokio::test]
async fn fallible_tool_function_can_be_named_error() {
    let result = function_named_error::ErrorTool.call("{}".to_string()).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: from a function named error");
}

#[tokio::test]
async fn fallible_tool_receives_parameter_named_error() {
    let result = ReportTool.call(r#"{"error": "boom"}"#.to_string()).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: boom");
}
