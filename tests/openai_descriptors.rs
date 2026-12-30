//! The JSON that `ToolSet<OpenAIToolDescriptor>` announces to the model.

use serde_json::{Value, json};
use toli::open_ai::{OpenAIFunctionTool, OpenAIToolDescriptor};
use toli::{ToolSet, async_tool, tool};

/// Gets the forecast.
///
/// Parameters:
/// - city: Name of the city.
#[tool]
pub fn forecast(city: String, days: Option<u8>) -> String {
    format!("{city} {days:?}")
}

#[async_tool]
pub async fn total(amounts: Option<Vec<f64>>, rounded: Option<bool>) -> String {
    format!("{amounts:?} {rounded:?}")
}

#[tool]
pub fn ping() -> String {
    "pong".to_string()
}

fn only_descriptor(tools: &ToolSet<OpenAIToolDescriptor>) -> Value {
    let descriptors = tools.get_tools();
    assert_eq!(descriptors.len(), 1);
    serde_json::to_value(&descriptors[0]).unwrap()
}

#[test]
fn announces_types_descriptions_and_required_arguments() {
    let mut tools = ToolSet::new();
    tools.add_tool(ForecastTool);

    assert_eq!(
        only_descriptor(&tools),
        json!({
            "name": "forecast",
            "description": "Gets the forecast.",
            "parameters": {
                "type": "object",
                "properties": {
                    "city": {"type": "string", "description": "Name of the city."},
                    "days": {"type": "integer", "description": "Days"}
                },
                "required": ["city"]
            }
        })
    );
}

#[test]
fn announces_array_items_and_omits_empty_required_list() {
    let mut tools = ToolSet::new();
    tools.add_async_tool(TotalTool);

    assert_eq!(
        only_descriptor(&tools),
        json!({
            "name": "total",
            "description": "Total",
            "parameters": {
                "type": "object",
                "properties": {
                    "amounts": {
                        "type": "array",
                        "description": "Amounts",
                        "items": {"type": "number"}
                    },
                    "rounded": {"type": "boolean", "description": "Rounded"}
                }
            }
        })
    );
}

#[test]
fn omits_parameters_for_tool_without_arguments() {
    let mut tools = ToolSet::new();
    tools.add_tool(PingTool);

    assert_eq!(
        only_descriptor(&tools),
        json!({"name": "ping", "description": "Ping"})
    );
}

#[test]
fn function_tool_wraps_the_descriptor() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(PingTool);

    let function_tool = OpenAIFunctionTool::new(tools.get_tools().remove(0));

    assert_eq!(
        serde_json::to_value(&function_tool).unwrap(),
        json!({"type": "function", "function": {"name": "ping", "description": "Ping"}})
    );
}
