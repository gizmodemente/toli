//! Tools built from functions without a return type.

use serde_json::Value;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{ToolSet, async_tool, tool};

#[tool]
pub fn silent() {}

#[async_tool]
pub async fn async_silent() {}

#[tokio::test]
async fn sync_tool_without_return_type_returns_null() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(SilentTool);

    let result = tools.dispatch("silent".to_string(), Value::Null).await;

    assert_eq!(result.unwrap(), "null");
}

#[tokio::test]
async fn async_tool_without_return_type_returns_null() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_async_tool(AsyncSilentTool);

    let result = tools
        .dispatch("async_silent".to_string(), Value::Null)
        .await;

    assert_eq!(result.unwrap(), "null");
}
