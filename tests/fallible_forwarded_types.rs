//! A `Result` return type forwarded by a `macro_rules!` macro is still a `Result`.

use serde_json::Value;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{ToolSet, tool};

macro_rules! tool_returning {
    ($return_type:ty) => {
        #[tool]
        pub fn forwarded() -> $return_type {
            Ok(5)
        }
    };
}

tool_returning!(Result<i64, String>);

#[tokio::test]
async fn forwarded_result_type_serializes_the_plain_ok_value() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(ForwardedTool);

    let result = tools.dispatch("forwarded".to_string(), Value::Null).await;

    assert_eq!(result.unwrap(), "5");
}
