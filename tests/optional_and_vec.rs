//! `Option<T>`, `Vec<T>` and `Option<Vec<T>>` arguments.

use toli::{ArgumentType, IATool, ToolError, tool};

#[tool]
pub fn optional(value: Option<u8>) -> Option<u8> {
    value
}

#[tool]
pub fn list(values: Vec<u8>) -> Vec<u8> {
    values
}

#[tool]
pub fn optional_list(values: Option<Vec<u8>>) -> Option<Vec<u8>> {
    values
}

fn u8_list_type() -> ArgumentType {
    ArgumentType::Vec(Box::new(ArgumentType::U8))
}

#[test]
fn optional_is_some_when_present() {
    let result = OptionalTool.call(r#"{"value": 7}"#.to_string());

    assert_eq!(result.unwrap(), Some(7));
}

#[test]
fn optional_is_none_when_null() {
    let result = OptionalTool.call(r#"{"value": null}"#.to_string());

    assert_eq!(result.unwrap(), None);
}

#[test]
fn optional_is_none_when_absent() {
    let result = OptionalTool.call("{}".to_string());

    assert_eq!(result.unwrap(), None);
}

#[test]
fn optional_rejects_invalid_value_instead_of_ignoring_it() {
    let error = OptionalTool
        .call(r#"{"value": 256}"#.to_string())
        .unwrap_err();

    assert!(matches!(
        error,
        ToolError::InvalidArgument { name, expected: ArgumentType::U8 } if name == "value"
    ));
}

#[test]
fn list_accepts_empty_array() {
    let result = ListTool.call(r#"{"values": []}"#.to_string());

    assert_eq!(result.unwrap(), Vec::<u8>::new());
}

#[test]
fn list_accepts_valid_elements() {
    let result = ListTool.call(r#"{"values": [1, "2", 255]}"#.to_string());

    assert_eq!(result.unwrap(), vec![1, 2, 255]);
}

#[test]
fn list_rejects_one_bad_element() {
    for json in [r#"{"values": [1, 256]}"#, r#"{"values": [1, null]}"#] {
        let error = ListTool.call(json.to_string()).unwrap_err();

        assert!(
            matches!(
                &error,
                ToolError::InvalidArgument { name, expected }
                    if name == "values" && *expected == u8_list_type()
            ),
            "{json} gave {error:?}"
        );
    }
}

#[test]
fn list_rejects_value_that_is_not_an_array() {
    let error = ListTool.call(r#"{"values": 1}"#.to_string()).unwrap_err();

    assert!(matches!(error, ToolError::InvalidArgument { name, .. } if name == "values"));
}

#[test]
fn required_list_is_missing_when_absent() {
    let error = ListTool.call("{}".to_string()).unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "values"));
}

#[test]
fn optional_list_is_some_when_present() {
    let result = OptionalListTool.call(r#"{"values": [1, 2]}"#.to_string());

    assert_eq!(result.unwrap(), Some(vec![1, 2]));
}

#[test]
fn optional_list_keeps_empty_array_as_some() {
    let result = OptionalListTool.call(r#"{"values": []}"#.to_string());

    assert_eq!(result.unwrap(), Some(Vec::new()));
}

#[test]
fn optional_list_is_none_when_null_or_absent() {
    for json in [r#"{"values": null}"#, "{}"] {
        let result = OptionalListTool.call(json.to_string());

        assert_eq!(result.unwrap(), None, "{json}");
    }
}

#[test]
fn optional_list_rejects_one_bad_element() {
    let error = OptionalListTool
        .call(r#"{"values": [1, -1]}"#.to_string())
        .unwrap_err();

    assert!(matches!(
        error,
        ToolError::InvalidArgument { name, expected }
            if name == "values" && expected == u8_list_type()
    ));
}
