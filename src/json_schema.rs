//! The JSON Schema that describes the arguments of a tool.

use crate::{ArgumentType, IAArgument};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Converts an empty description to `None`, so that it is not serialized.
pub(crate) fn get_optional_description(description: String) -> Option<String> {
    if description.is_empty() {
        None
    } else {
        Some(description)
    }
}

/// The schema of the object that holds the arguments of a tool.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct ObjectSchema {
    #[serde(rename = "type")]
    object_type: String,
    properties: BTreeMap<String, PropertySchema>,
    #[serde(skip_serializing_if = "Option::is_none")]
    required: Option<Vec<String>>,
}

impl ObjectSchema {
    pub(crate) fn new(arguments: HashMap<String, IAArgument>) -> Self {
        let mut required: Vec<String> = arguments
            .iter()
            .filter(|(_, argument)| argument.required)
            .map(|(name, _)| name.clone())
            .collect();
        required.sort();

        let properties = arguments
            .into_iter()
            .map(|(name, argument)| {
                let property = PropertySchema::new(argument.arg_type, argument.description);
                (name, property)
            })
            .collect();

        ObjectSchema {
            object_type: "object".to_string(),
            properties,
            required: if required.is_empty() {
                None
            } else {
                Some(required)
            },
        }
    }
}

/// The schema of one argument, or of the items of an array.
#[derive(Debug, Serialize, Deserialize, Clone)]
struct PropertySchema {
    #[serde(rename = "type")]
    property_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Box<PropertySchema>>,
}

impl PropertySchema {
    fn new(arg_type: ArgumentType, description: String) -> Self {
        let (property_type, items) = match arg_type {
            ArgumentType::I8
            | ArgumentType::U8
            | ArgumentType::I16
            | ArgumentType::U16
            | ArgumentType::I32
            | ArgumentType::U32
            | ArgumentType::I64
            | ArgumentType::U64 => ("integer", None),
            ArgumentType::Text => ("string", None),
            ArgumentType::Boolean => ("boolean", None),
            ArgumentType::Float => ("number", None),
            ArgumentType::Vec(item_type) => {
                // The description belongs to the array, not to its items.
                let items = PropertySchema::new(*item_type, String::new());
                ("array", Some(Box::new(items)))
            }
        };

        PropertySchema {
            property_type: property_type.to_string(),
            description: get_optional_description(description),
            items,
        }
    }
}
