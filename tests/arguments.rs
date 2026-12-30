//! Rejection of bad arguments by the `call` method of a synchronous tool.

use toli::{ArgumentType, IATool, ToolError, tool};

#[tool]
pub fn repeat(word: String, times: u8) -> String {
    word.repeat(usize::from(times))
}

#[tool]
pub fn answer() -> u8 {
    42
}

fn call(json: &str) -> Result<String, ToolError> {
    RepeatTool.call(json.to_string())
}

#[test]
fn accepts_valid_arguments() {
    assert_eq!(call(r#"{"word": "ab", "times": 2}"#).unwrap(), "abab");
}

#[test]
fn ignores_unknown_arguments() {
    let result = call(r#"{"word": "ab", "times": 1, "extra": true}"#);

    assert_eq!(result.unwrap(), "ab");
}

#[test]
fn reports_missing_required_argument_by_name() {
    let error = call(r#"{"word": "ab"}"#).unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "times"));
}

#[test]
fn reports_null_required_argument_as_missing() {
    let error = call(r#"{"word": null, "times": 2}"#).unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "word"));
}

#[test]
fn reports_wrong_type_with_name_and_expected_type() {
    let error = call(r#"{"word": "ab", "times": [2]}"#).unwrap_err();

    assert!(matches!(
        error,
        ToolError::InvalidArgument { name, expected: ArgumentType::U8 } if name == "times"
    ));
}

#[test]
fn reports_out_of_range_number_as_invalid_argument() {
    let error = call(r#"{"word": "ab", "times": 1000}"#).unwrap_err();

    assert!(matches!(
        error,
        ToolError::InvalidArgument { name, expected: ArgumentType::U8 } if name == "times"
    ));
}

#[test]
fn error_message_does_not_contain_the_received_value() {
    let error = call(r#"{"word": "ab", "times": "secret"}"#).unwrap_err();

    assert_eq!(error.to_string(), "invalid argument `times`: expected u8");
}

#[test]
fn rejects_invalid_json() {
    let error = call(r#"{"word": "ab""#).unwrap_err();

    assert!(matches!(error, ToolError::InvalidJson(_)));
}

#[test]
fn rejects_json_that_is_not_an_object() {
    for json in [r#"["ab", 2]"#, "2", r#""ab""#, "true"] {
        let error = call(json).unwrap_err();

        assert!(
            matches!(error, ToolError::ArgumentsNotAnObject),
            "{json} gave {error:?}"
        );
    }
}

#[test]
fn reports_missing_argument_for_blank_input() {
    let error = call("").unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "word"));
}

#[test]
fn rejects_deeply_nested_json_without_overflowing_the_stack() {
    let error = call(&"[".repeat(200_000)).unwrap_err();

    assert!(matches!(error, ToolError::InvalidJson(_)));
}

#[test]
fn tool_without_parameters_still_validates_its_input() {
    let error = AnswerTool.call("{".to_string()).unwrap_err();

    assert!(matches!(error, ToolError::InvalidJson(_)));
}
