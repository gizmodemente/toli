//! Names written as raw identifiers, such as `r#type`, are announced without the `r#`.

use toli::{IATool, tool};

#[tool]
pub fn kind(r#type: String) -> String {
    r#type
}

#[tool]
pub fn r#match() -> bool {
    true
}

#[test]
fn announces_raw_function_name_without_its_prefix() {
    assert_eq!(MatchTool.get_description().name, "match");
}

#[test]
fn announces_raw_identifier_without_its_prefix() {
    let definition = KindTool.get_description();

    assert!(definition.arguments.contains_key("type"));
}

#[test]
fn reads_raw_identifier_argument_by_its_plain_name() {
    let result = KindTool.call(r#"{"type": "a"}"#.to_string());

    assert_eq!(result.unwrap(), "a");
}

#[test]
fn names_raw_identifier_argument_without_its_prefix() {
    let definition = KindTool.get_description();

    assert_eq!(definition.arguments["type"].name, "type");
}

#[test]
fn describes_raw_identifier_argument_without_its_prefix() {
    let definition = KindTool.get_description();

    assert_eq!(definition.arguments["type"].description, "Type");
}

#[test]
fn describes_raw_function_name_without_its_prefix() {
    assert_eq!(MatchTool.get_description().description, "Match");
}
