//! Descriptors are serialized in a deterministic order.
//!
//! The tests read the JSON text, because a `serde_json::Value` can reorder the keys of
//! its objects and would hide the order of the descriptor.

use serde::Serialize;
use toli::claude::ClaudeToolDescriptor;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{IADescriptor, IATool, ToolSet, async_tool, tool};

#[tool]
pub fn delta() {}

#[tool]
pub fn alpha() {}

#[async_tool]
pub async fn foxtrot() {}

#[tool]
pub fn charlie() {}

#[async_tool]
pub async fn echo() {}

#[tool]
pub fn bravo() {}

#[tool]
pub fn unordered(delta: u8, alpha: u8, foxtrot: u8, charlie: u8, echo: u8, bravo: u8) -> u8 {
    delta + alpha + foxtrot + charlie + echo + bravo
}

const SORTED_TOOL_NAMES: [&str; 6] = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"];

const SORTED_PROPERTIES: &str = concat!(
    r#""properties":{"#,
    r#""alpha":{"type":"integer","description":"Alpha"},"#,
    r#""bravo":{"type":"integer","description":"Bravo"},"#,
    r#""charlie":{"type":"integer","description":"Charlie"},"#,
    r#""delta":{"type":"integer","description":"Delta"},"#,
    r#""echo":{"type":"integer","description":"Echo"},"#,
    r#""foxtrot":{"type":"integer","description":"Foxtrot"}}"#,
);

const SORTED_REQUIRED: &str = r#""required":["alpha","bravo","charlie","delta","echo","foxtrot"]"#;

fn tool_names<D: IADescriptor>() -> Vec<String> {
    let mut tools: ToolSet<D> = ToolSet::new();
    tools.add_tool(DeltaTool);
    tools.add_tool(AlphaTool);
    tools.add_async_tool(FoxtrotTool);
    tools.add_tool(CharlieTool);
    tools.add_async_tool(EchoTool);
    tools.add_tool(BravoTool);

    tools.get_tools().iter().map(name_of).collect()
}

fn name_of(descriptor: &impl Serialize) -> String {
    let json = serde_json::to_value(descriptor).unwrap();
    json["name"].as_str().unwrap().to_string()
}

fn unordered_json<D: IADescriptor>() -> String {
    let descriptor = D::from_ai_tool_definition(UnorderedTool.get_description());
    serde_json::to_string(&descriptor).unwrap()
}

fn assert_contains(json: &str, expected: &str) {
    assert!(json.contains(expected), "{expected} not found in {json}");
}

#[test]
fn claude_tools_are_sorted_by_name() {
    assert_eq!(tool_names::<ClaudeToolDescriptor>(), SORTED_TOOL_NAMES);
}

#[test]
fn openai_tools_are_sorted_by_name() {
    assert_eq!(tool_names::<OpenAIToolDescriptor>(), SORTED_TOOL_NAMES);
}

#[test]
fn claude_properties_are_sorted_by_name() {
    assert_contains(&unordered_json::<ClaudeToolDescriptor>(), SORTED_PROPERTIES);
}

#[test]
fn openai_properties_are_sorted_by_name() {
    assert_contains(&unordered_json::<OpenAIToolDescriptor>(), SORTED_PROPERTIES);
}

#[test]
fn claude_required_arguments_are_sorted_by_name() {
    assert_contains(&unordered_json::<ClaudeToolDescriptor>(), SORTED_REQUIRED);
}

#[test]
fn openai_required_arguments_are_sorted_by_name() {
    assert_contains(&unordered_json::<OpenAIToolDescriptor>(), SORTED_REQUIRED);
}
