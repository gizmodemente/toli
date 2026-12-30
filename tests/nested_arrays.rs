//! Arrays of arrays and arrays of optional values.

use serde_json::json;
use toli::open_ai::OpenAIToolDescriptor;
use toli::{ArgumentType, IATool, ToolSet, tool};

#[tool]
pub fn matrix(rows: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    rows
}

#[tool]
pub fn gaps(values: Vec<Option<u8>>) -> Vec<Option<u8>> {
    values
}

#[test]
fn converts_nested_arrays() {
    let result = MatrixTool.call(r#"{"rows": [[1, 2], [], [3]]}"#.to_string());

    assert_eq!(result.unwrap(), vec![vec![1, 2], vec![], vec![3]]);
}

#[test]
fn describes_nested_array_type() {
    let definition = MatrixTool.get_description();

    let inner = ArgumentType::Vec(Box::new(ArgumentType::I32));
    assert_eq!(
        definition.arguments["rows"].arg_type,
        ArgumentType::Vec(Box::new(inner))
    );
}

#[test]
fn announces_nested_items() {
    let mut tools: ToolSet<OpenAIToolDescriptor> = ToolSet::new();
    tools.add_tool(MatrixTool);

    let descriptor = serde_json::to_value(&tools.get_tools()[0]).unwrap();

    assert_eq!(
        descriptor["parameters"]["properties"]["rows"],
        json!({
            "type": "array",
            "description": "Rows",
            "items": {"type": "array", "items": {"type": "integer"}}
        })
    );
}

#[test]
fn accepts_null_elements_in_array_of_optionals() {
    let result = GapsTool.call(r#"{"values": [1, null, 3]}"#.to_string());

    assert_eq!(result.unwrap(), vec![Some(1), None, Some(3)]);
}
