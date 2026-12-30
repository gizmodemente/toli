//! The JSON that `ToolSet<ClaudeToolDescriptor>` announces to the model, and the
//! dispatch of its `tool_use` blocks.

use serde_json::{Value, json};
use std::collections::HashMap;
use toli::claude::ClaudeToolDescriptor;
use toli::{
    ArgumentType, IAArgument, IADescriptor, IATool, IAToolDefinition, ToolError, ToolSet,
    async_tool, tool,
};

/// Gets the forecast.
///
/// Parameters:
/// - city: Name of the city.
#[tool]
pub fn forecast(city: String, days: Option<u8>) -> String {
    format!("{city} {days:?}")
}

#[tool]
pub fn signed(a: i8, b: i16, c: i32, d: i64) -> String {
    format!("{a} {b} {c} {d}")
}

#[tool]
pub fn unsigned(a: u8, b: u16, c: u32, d: u64) -> String {
    format!("{a} {b} {c} {d}")
}

#[tool]
pub fn scalars(ratio: f64, enabled: bool, label: String) -> String {
    format!("{ratio} {enabled} {label}")
}

#[tool]
pub fn arrays(list: Vec<String>, matrix: Vec<Vec<i32>>) -> String {
    format!("{list:?} {matrix:?}")
}

#[tool]
pub fn search(query: Option<String>, limit: Option<u32>) -> String {
    format!("{query:?} {limit:?}")
}

#[tool]
pub fn ping() -> String {
    "pong".to_string()
}

#[async_tool]
pub async fn double(number: i64) -> i64 {
    number * 2
}

fn only_descriptor(tools: &ToolSet<ClaudeToolDescriptor>) -> Value {
    let descriptors = tools.get_tools();
    assert_eq!(descriptors.len(), 1);
    serde_json::to_value(&descriptors[0]).unwrap()
}

fn properties_of(tool: impl IATool) -> Value {
    let descriptor = ClaudeToolDescriptor::from_ai_tool_definition(tool.get_description());
    let mut json = serde_json::to_value(&descriptor).unwrap();
    json["input_schema"]["properties"].take()
}

fn forecast_tools() -> ToolSet<ClaudeToolDescriptor> {
    let mut tools = ToolSet::new();
    tools.add_tool(ForecastTool);
    tools
}

#[test]
fn announces_name_description_and_input_schema() {
    let tools = forecast_tools();

    assert_eq!(
        only_descriptor(&tools),
        json!({
            "name": "forecast",
            "description": "Gets the forecast.",
            "input_schema": {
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
fn announces_every_signed_integer_type_as_integer() {
    assert_eq!(
        properties_of(SignedTool),
        json!({
            "a": {"type": "integer", "description": "A"},
            "b": {"type": "integer", "description": "B"},
            "c": {"type": "integer", "description": "C"},
            "d": {"type": "integer", "description": "D"}
        })
    );
}

#[test]
fn announces_every_unsigned_integer_type_as_integer() {
    assert_eq!(
        properties_of(UnsignedTool),
        json!({
            "a": {"type": "integer", "description": "A"},
            "b": {"type": "integer", "description": "B"},
            "c": {"type": "integer", "description": "C"},
            "d": {"type": "integer", "description": "D"}
        })
    );
}

#[test]
fn announces_f64_as_number() {
    assert_eq!(properties_of(ScalarsTool)["ratio"]["type"], "number");
}

#[test]
fn announces_bool_as_boolean() {
    assert_eq!(properties_of(ScalarsTool)["enabled"]["type"], "boolean");
}

#[test]
fn announces_string_as_string() {
    assert_eq!(properties_of(ScalarsTool)["label"]["type"], "string");
}

#[test]
fn announces_the_items_of_an_array() {
    assert_eq!(
        properties_of(ArraysTool)["list"],
        json!({
            "type": "array",
            "description": "List",
            "items": {"type": "string"}
        })
    );
}

#[test]
fn announces_the_items_of_a_nested_array() {
    assert_eq!(
        properties_of(ArraysTool)["matrix"],
        json!({
            "type": "array",
            "description": "Matrix",
            "items": {"type": "array", "items": {"type": "integer"}}
        })
    );
}

#[test]
fn omits_required_when_every_argument_is_optional() {
    let mut tools = ToolSet::new();
    tools.add_tool(SearchTool);

    assert_eq!(
        only_descriptor(&tools)["input_schema"],
        json!({
            "type": "object",
            "properties": {
                "limit": {"type": "integer", "description": "Limit"},
                "query": {"type": "string", "description": "Query"}
            }
        })
    );
}

#[test]
fn announces_empty_input_schema_for_tool_without_arguments() {
    let mut tools = ToolSet::new();
    tools.add_tool(PingTool);

    assert_eq!(
        only_descriptor(&tools),
        json!({
            "name": "ping",
            "description": "Ping",
            "input_schema": {"type": "object", "properties": {}}
        })
    );
}

#[test]
fn omits_empty_tool_description() {
    let definition = IAToolDefinition {
        name: "silent".to_string(),
        description: String::new(),
        arguments: HashMap::new(),
    };

    let descriptor = ClaudeToolDescriptor::from_ai_tool_definition(definition);

    assert_eq!(
        serde_json::to_value(&descriptor).unwrap(),
        json!({
            "name": "silent",
            "input_schema": {"type": "object", "properties": {}}
        })
    );
}

#[test]
fn omits_empty_argument_description() {
    let argument = IAArgument {
        name: "id".to_string(),
        description: String::new(),
        arg_type: ArgumentType::U8,
        required: true,
    };
    let definition = IAToolDefinition {
        name: "find".to_string(),
        description: "Finds.".to_string(),
        arguments: HashMap::from([("id".to_string(), argument)]),
    };

    let descriptor = ClaudeToolDescriptor::from_ai_tool_definition(definition);

    assert_eq!(
        serde_json::to_value(&descriptor).unwrap()["input_schema"]["properties"]["id"],
        json!({"type": "integer"})
    );
}

#[test]
fn announces_an_async_tool() {
    let mut tools = ToolSet::new();
    tools.add_async_tool(DoubleTool);

    assert_eq!(
        only_descriptor(&tools),
        json!({
            "name": "double",
            "description": "Double",
            "input_schema": {
                "type": "object",
                "properties": {"number": {"type": "integer", "description": "Number"}},
                "required": ["number"]
            }
        })
    );
}

#[tokio::test]
async fn dispatches_the_input_object_of_a_tool_use_block() {
    let tools = forecast_tools();
    let tool_use = json!({
        "type": "tool_use",
        "id": "toolu_1",
        "name": "forecast",
        "input": {"city": "Madrid", "days": 3}
    });

    let result = tools
        .dispatch("forecast".to_string(), tool_use["input"].clone())
        .await;

    assert_eq!(result.unwrap(), r#""Madrid Some(3)""#);
}

#[tokio::test]
async fn reports_missing_argument_of_a_tool_use_block() {
    let tools = forecast_tools();
    let tool_use = json!({
        "type": "tool_use",
        "id": "toolu_1",
        "name": "forecast",
        "input": {"days": 3}
    });

    let result = tools
        .dispatch("forecast".to_string(), tool_use["input"].clone())
        .await;

    let error = result.unwrap_err();
    assert!(matches!(error, ToolError::MissingArgument { name } if name == "city"));
}
