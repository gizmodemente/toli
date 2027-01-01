//! Synchronous tools built from functions that return a `Result`.

use serde_json::{Value, json};
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{IATool, ToolError, ToolSet, tool};

#[tool]
pub fn divide(dividend: i64, divisor: i64) -> Result<i64, String> {
    dividend
        .checked_div(divisor)
        .ok_or_else(|| format!("cannot divide {dividend} by {divisor}"))
}

#[tool]
pub fn static_message() -> Result<i64, &'static str> {
    Err("nothing to read")
}

#[tool]
pub fn read_file(found: bool) -> std::io::Result<String> {
    if found {
        Ok("content".to_string())
    } else {
        Err(std::io::Error::other("disk unplugged"))
    }
}

/// A custom error with a source.
#[derive(Debug)]
struct BadPort {
    port: String,
    source: ParseIntError,
}

impl fmt::Display for BadPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad port {}", self.port)
    }
}

impl Error for BadPort {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

mod custom {
    use super::BadPort;

    #[toli::tool]
    pub fn parse_port(port: String) -> Result<u16, BadPort> {
        port.parse().map_err(|source| BadPort { port, source })
    }
}

#[tool]
pub fn boxed_failure() -> Result<i64, Box<dyn Error + Send + Sync>> {
    Err("already boxed".into())
}

#[tool]
pub fn qualified(fail: bool) -> std::result::Result<i64, String> {
    if fail {
        Err("qualified failure".to_string())
    } else {
        Ok(7)
    }
}

#[tool]
pub fn save(fail: bool) -> Result<(), String> {
    if fail {
        Err("not saved".to_string())
    } else {
        Ok(())
    }
}

type Outcome = Result<i64, String>;

#[tool]
pub fn aliased(fail: bool) -> Outcome {
    if fail {
        Err("kept as a value".to_string())
    } else {
        Ok(5)
    }
}

#[tool]
pub fn never_runs(count: u8) -> Result<u8, String> {
    panic!("the function must not run with rejected arguments, but received {count}")
}

#[tool]
pub fn maybe() -> Result<Option<i64>, String> {
    Ok(Some(3))
}

#[tool]
pub fn nothing_found() -> Result<Option<i64>, String> {
    Ok(None)
}

#[tool]
pub fn numbers() -> Result<Vec<i64>, String> {
    Ok(vec![1, 2])
}

#[tool]
pub fn nested() -> Result<Result<i64, String>, String> {
    Ok(Err("inner".to_string()))
}

mod function_named_error {
    #[toli::tool]
    pub fn error() -> Result<i64, String> {
        Err("from a function named error".to_string())
    }
}

#[tool]
pub fn report(error: String) -> Result<String, String> {
    Err(error)
}

async fn dispatch<T>(tool: T, arguments: Value) -> Result<String, ToolError>
where
    T: IATool + Send + Sync + 'static,
    T::OriginalReturnType: serde::Serialize,
{
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    let name = tool.get_description().name;
    tools.add_tool(tool);
    tools.dispatch(name, arguments).await
}

fn failure_message(error: ToolError) -> String {
    assert!(matches!(error, ToolError::ToolFailed(_)), "{error:?}");
    error.to_string()
}

#[test]
fn call_returns_the_plain_ok_value() {
    let result = DivideTool.call(r#"{"dividend": 10, "divisor": 2}"#.to_string());

    let value: i64 = result.unwrap();
    assert_eq!(value, 5);
}

#[tokio::test]
async fn dispatch_serializes_the_plain_ok_value() {
    let result = dispatch(DivideTool, json!({"dividend": 10, "divisor": 2})).await;

    assert_eq!(result.unwrap(), "5");
}

#[test]
fn call_reports_the_error_as_a_tool_failure() {
    let result = DivideTool.call(r#"{"dividend": 1, "divisor": 0}"#.to_string());

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: cannot divide 1 by 0");
}

#[tokio::test]
async fn dispatch_reports_the_error_as_a_tool_failure() {
    let result = dispatch(DivideTool, json!({"dividend": 1, "divisor": 0})).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: cannot divide 1 by 0");
}

#[test]
fn static_str_can_be_the_error_type() {
    let error = StaticMessageTool.call("{}".to_string()).unwrap_err();

    assert_eq!(failure_message(error), "the tool failed: nothing to read");
}

#[test]
fn io_result_returns_the_ok_value() {
    let result = ReadFileTool.call(r#"{"found": true}"#.to_string());

    assert_eq!(result.unwrap(), "content");
}

#[test]
fn io_result_reports_its_error() {
    let result = ReadFileTool.call(r#"{"found": false}"#.to_string());

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: disk unplugged");
}

#[test]
fn custom_error_message_is_reported() {
    let result = custom::ParsePortTool.call(r#"{"port": "x"}"#.to_string());

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: bad port x");
}

#[test]
fn custom_error_can_be_downcast() {
    let result = custom::ParsePortTool.call(r#"{"port": "x"}"#.to_string());

    let Err(ToolError::ToolFailed(error)) = result else {
        panic!("expected a tool failure, got {result:?}");
    };
    let bad_port = error.downcast_ref::<BadPort>().expect("a BadPort");
    assert_eq!(bad_port.port, "x");
}

#[test]
fn source_of_the_failure_is_the_source_of_the_custom_error() {
    let result = custom::ParsePortTool.call(r#"{"port": "x"}"#.to_string());

    let error = result.unwrap_err();
    let source = error.source().expect("BadPort has a source");
    assert!(source.is::<ParseIntError>(), "{source:?}");
}

#[test]
fn boxed_error_can_be_the_error_type() {
    let error = BoxedFailureTool.call("{}".to_string()).unwrap_err();

    assert_eq!(failure_message(error), "the tool failed: already boxed");
}

#[test]
fn fully_qualified_result_returns_the_ok_value() {
    let result = QualifiedTool.call(r#"{"fail": false}"#.to_string());

    assert_eq!(result.unwrap(), 7);
}

#[test]
fn fully_qualified_result_reports_its_error() {
    let result = QualifiedTool.call(r#"{"fail": true}"#.to_string());

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: qualified failure");
}

#[tokio::test]
async fn unit_success_is_dispatched_as_null() {
    let result = dispatch(SaveTool, json!({"fail": false})).await;

    assert_eq!(result.unwrap(), "null");
}

#[tokio::test]
async fn unit_result_reports_its_error() {
    let result = dispatch(SaveTool, json!({"fail": true})).await;

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: not saved");
}

#[tokio::test]
async fn alias_with_another_name_serializes_ok_as_a_result() {
    let result = dispatch(AliasedTool, json!({"fail": false})).await;

    assert_eq!(result.unwrap(), r#"{"Ok":5}"#);
}

#[tokio::test]
async fn alias_with_another_name_serializes_err_as_a_successful_value() {
    let result = dispatch(AliasedTool, json!({"fail": true})).await;

    assert_eq!(result.unwrap(), r#"{"Err":"kept as a value"}"#);
}

#[test]
fn missing_argument_is_not_a_tool_failure() {
    let error = NeverRunsTool.call("{}".to_string()).unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "count"));
}

#[test]
fn invalid_argument_is_not_a_tool_failure() {
    let error = NeverRunsTool
        .call(r#"{"count": -1}"#.to_string())
        .unwrap_err();

    assert!(matches!(error, ToolError::InvalidArgument { name, .. } if name == "count"));
}

#[tokio::test]
async fn optional_ok_value_is_serialized_without_a_wrapper() {
    let result = dispatch(MaybeTool, Value::Null).await;

    assert_eq!(result.unwrap(), "3");
}

#[tokio::test]
async fn empty_optional_ok_value_is_serialized_as_null() {
    let result = dispatch(NothingFoundTool, Value::Null).await;

    assert_eq!(result.unwrap(), "null");
}

#[tokio::test]
async fn vector_ok_value_is_serialized_as_an_array() {
    let result = dispatch(NumbersTool, Value::Null).await;

    assert_eq!(result.unwrap(), "[1,2]");
}

#[tokio::test]
async fn only_the_outer_result_is_unwrapped() {
    let result = dispatch(NestedTool, Value::Null).await;

    assert_eq!(result.unwrap(), r#"{"Err":"inner"}"#);
}

#[test]
fn fallible_tool_function_can_be_named_error() {
    let result = function_named_error::ErrorTool.call("{}".to_string());

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: from a function named error");
}

#[test]
fn fallible_tool_receives_parameter_named_error() {
    let result = ReportTool.call(r#"{"error": "boom"}"#.to_string());

    let message = failure_message(result.unwrap_err());
    assert_eq!(message, "the tool failed: boom");
}
