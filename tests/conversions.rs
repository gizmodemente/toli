//! Which JSON values are accepted for numbers, booleans and strings.

use toli::{ArgumentType, IATool, ToolError, tool};

#[tool]
pub fn integer(value: i32) -> i32 {
    value
}

#[tool]
pub fn float(value: f64) -> f64 {
    value
}

#[tool]
pub fn boolean(value: bool) -> bool {
    value
}

#[tool]
pub fn text(value: String) -> String {
    value
}

fn call<T: IATool>(tool: T, value: &str) -> Result<T::OriginalReturnType, ToolError> {
    tool.call(format!(r#"{{"value": {value}}}"#))
}

fn assert_invalid<T: std::fmt::Debug>(result: Result<T, ToolError>, expected_type: ArgumentType) {
    let error = result.unwrap_err();

    assert!(
        matches!(
            &error,
            ToolError::InvalidArgument { name, expected }
                if name == "value" && *expected == expected_type
        ),
        "got {error:?}"
    );
}

#[test]
fn integer_is_accepted_as_string() {
    assert_eq!(call(IntegerTool, r#""-42""#).unwrap(), -42);
}

#[test]
fn integer_rejects_unparsable_strings() {
    for value in [r#""abc""#, r#""""#, r#"" 42""#, r#""1.5""#] {
        assert_invalid(call(IntegerTool, value), ArgumentType::I32);
    }
}

#[test]
fn integer_rejects_out_of_range_string() {
    assert_invalid(call(IntegerTool, r#""2147483648""#), ArgumentType::I32);
}

#[test]
fn integer_rejects_fractional_number() {
    assert_invalid(call(IntegerTool, "1.5"), ArgumentType::I32);
}

#[test]
fn integer_rejects_boolean() {
    assert_invalid(call(IntegerTool, "true"), ArgumentType::I32);
}

#[test]
fn float_is_accepted_as_string() {
    assert_eq!(call(FloatTool, r#""2.5""#).unwrap(), 2.5);
}

#[test]
fn float_accepts_integer() {
    assert_eq!(call(FloatTool, "3").unwrap(), 3.0);
}

#[test]
fn float_rejects_unparsable_string() {
    assert_invalid(call(FloatTool, r#""2,5""#), ArgumentType::Float);
}

#[test]
fn float_rejects_strings_that_are_not_finite_numbers() {
    for value in [r#""nan""#, r#""inf""#, r#""-infinity""#, r#""1e999""#] {
        assert_invalid(call(FloatTool, value), ArgumentType::Float);
    }
}

#[test]
fn boolean_is_accepted_as_string() {
    assert!(call(BooleanTool, r#""true""#).unwrap());
    assert!(!call(BooleanTool, r#""false""#).unwrap());
}

#[test]
fn boolean_rejects_unparsable_string() {
    assert_invalid(call(BooleanTool, r#""yes""#), ArgumentType::Boolean);
}

#[test]
fn boolean_rejects_number() {
    assert_invalid(call(BooleanTool, "1"), ArgumentType::Boolean);
}

#[test]
fn string_rejects_number() {
    assert_invalid(call(TextTool, "42"), ArgumentType::Text);
}

#[test]
fn string_rejects_boolean() {
    assert_invalid(call(TextTool, "true"), ArgumentType::Text);
}
