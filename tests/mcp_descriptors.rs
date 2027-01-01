//! The JSON that `ToolSet<McpToolDescriptor>` announces in a `tools/list` result.
//! The schema of each argument type is shared with Claude and tested in `claude_descriptors.rs`.

use serde_json::{Value, json};
use std::collections::HashMap;
use toli::mcp::McpToolDescriptor;
use toli::{IADescriptor, IAToolDefinition, ToolSet, async_tool, tool};

/// Gets the forecast.
///
/// Parameters:
/// - city: Name of the city.
#[tool]
pub fn forecast(city: String, days: Option<u8>, hours: Vec<u8>) -> String {
    format!("{city} {days:?} {hours:?}")
}

#[tool]
pub fn ping() -> String {
    "pong".to_string()
}

#[async_tool]
pub async fn double(number: i64) -> i64 {
    number * 2
}

fn announced(tools: &ToolSet<McpToolDescriptor>) -> Value {
    serde_json::to_value(tools.get_tools()).unwrap()
}

#[test]
fn announces_name_description_and_input_schema() {
    let mut tools = ToolSet::new();
    tools.add_tool(ForecastTool);

    assert_eq!(
        announced(&tools),
        json!([{
            "name": "forecast",
            "description": "Gets the forecast.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "city": {"type": "string", "description": "Name of the city."},
                    "days": {"type": "integer", "description": "Days"},
                    "hours": {
                        "type": "array",
                        "description": "Hours",
                        "items": {"type": "integer"}
                    }
                },
                "required": ["city", "hours"]
            }
        }])
    );
}

#[test]
fn announces_empty_input_schema_for_tool_without_arguments() {
    let mut tools = ToolSet::new();
    tools.add_tool(PingTool);

    assert_eq!(
        announced(&tools),
        json!([{
            "name": "ping",
            "description": "Ping",
            "inputSchema": {"type": "object", "properties": {}}
        }])
    );
}

#[test]
fn announces_an_async_tool() {
    let mut tools = ToolSet::new();
    tools.add_async_tool(DoubleTool);

    assert_eq!(
        announced(&tools),
        json!([{
            "name": "double",
            "description": "Double",
            "inputSchema": {
                "type": "object",
                "properties": {"number": {"type": "integer", "description": "Number"}},
                "required": ["number"]
            }
        }])
    );
}

#[test]
fn omits_empty_tool_description() {
    let definition = IAToolDefinition {
        name: "silent".to_string(),
        description: String::new(),
        arguments: HashMap::new(),
    };

    let descriptor = McpToolDescriptor::from_ai_tool_definition(definition);

    assert_eq!(
        serde_json::to_value(&descriptor).unwrap(),
        json!({
            "name": "silent",
            "inputSchema": {"type": "object", "properties": {}}
        })
    );
}
