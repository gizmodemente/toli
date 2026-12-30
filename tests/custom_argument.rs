//! A type of the user can be an argument by implementing `ToolArgument`.

use serde_json::Value;
use toli::{ArgumentType, IATool, ToolArgument, ToolError, tool};

pub struct City(String);

impl ToolArgument for City {
    fn argument_type() -> ArgumentType {
        ArgumentType::Text
    }

    fn from_json(value: &Value) -> Option<Self> {
        String::from_json(value).map(City)
    }
}

/// An optional argument that has a default value instead of being an `Option`.
pub struct Days(u8);

impl ToolArgument for Days {
    const REQUIRED: bool = false;

    fn argument_type() -> ArgumentType {
        ArgumentType::U8
    }

    fn from_json(value: &Value) -> Option<Self> {
        if value.is_null() {
            Some(Days(1))
        } else {
            u8::from_json(value).map(Days)
        }
    }
}

#[tool]
pub fn forecast(city: City, days: Days) -> String {
    format!("{}: {}", city.0, days.0)
}

fn call(json: &str) -> Result<String, ToolError> {
    ForecastTool.call(json.to_string())
}

#[test]
fn custom_types_are_converted() {
    let result = call(r#"{"city": "Vigo", "days": 3}"#);

    assert_eq!(result.unwrap(), "Vigo: 3");
}

#[test]
fn optional_custom_type_receives_null_when_absent() {
    let result = call(r#"{"city": "Vigo"}"#);

    assert_eq!(result.unwrap(), "Vigo: 1");
}

#[test]
fn required_custom_type_must_be_present() {
    let error = call("{}").unwrap_err();

    assert!(matches!(error, ToolError::MissingArgument { name } if name == "city"));
}

#[test]
fn custom_types_reject_values_they_cannot_convert() {
    let error = call(r#"{"city": 1}"#).unwrap_err();

    assert!(matches!(error, ToolError::InvalidArgument { name, .. } if name == "city"));
}

#[test]
fn description_reports_which_arguments_are_required() {
    let arguments = ForecastTool.get_description().arguments;

    assert!(arguments["city"].required);
    assert!(!arguments["days"].required);
}
