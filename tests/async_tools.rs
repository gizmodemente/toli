//! The `call` method of an asynchronous tool.

use toli::{ArgumentType, IAAsyncTool, ToolError, async_tool};

#[async_tool]
pub async fn double(value: i32) -> i64 {
    i64::from(value) * 2
}

#[async_tool]
pub async fn ping() -> String {
    "pong".to_string()
}

async fn call(json: &str) -> Result<i64, ToolError> {
    DoubleTool.call(json.to_string()).await
}

#[tokio::test]
async fn returns_the_result_of_the_function() {
    assert_eq!(call(r#"{"value": 21}"#).await.unwrap(), 42);
}

#[tokio::test]
async fn reports_missing_argument() {
    let error = call("{}").await.unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "value"));
}

#[tokio::test]
async fn reports_null_argument_as_missing() {
    let error = call(r#"{"value": null}"#).await.unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "value"));
}

#[tokio::test]
async fn reports_wrong_type() {
    let error = call(r#"{"value": "abc"}"#).await.unwrap_err();

    assert!(matches!(
        error,
        ToolError::InvalidArgument { name, expected: ArgumentType::I32 } if name == "value"
    ));
}

#[tokio::test]
async fn reports_out_of_range_number() {
    let error = call(r#"{"value": 2147483648}"#).await.unwrap_err();

    assert!(matches!(error, ToolError::InvalidArgument { name, .. } if name == "value"));
}

#[tokio::test]
async fn rejects_invalid_json() {
    let error = call("{").await.unwrap_err();

    assert!(matches!(error, ToolError::InvalidJson(_)));
}

#[tokio::test]
async fn rejects_json_that_is_not_an_object() {
    let error = call("[21]").await.unwrap_err();

    assert!(matches!(error, ToolError::ArgumentsNotAnObject));
}

#[tokio::test]
async fn tool_without_parameters_accepts_blank_input() {
    let result = PingTool.call(String::new()).await;

    assert_eq!(result.unwrap(), "pong");
}

#[tokio::test]
async fn tool_without_parameters_still_validates_its_input() {
    let error = PingTool.call("{".to_string()).await.unwrap_err();

    assert!(matches!(error, ToolError::InvalidJson(_)));
}
