//! Tool descriptions in the format of the Anthropic Messages API.

use crate::json_schema::{ObjectSchema, get_optional_description};
use crate::{IADescriptor, IAToolDefinition};
use serde::{Deserialize, Serialize};

/// Describes a tool in the format of the Anthropic Messages API, used by Claude models.
/// It goes in the `tools` array of a request as is, without an envelope.
///
/// The API only accepts names of 1 to 128 ASCII letters, digits, `_` and `-`,
/// which `toli` does not check.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ClaudeToolDescriptor {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    input_schema: ObjectSchema,
}

impl IADescriptor for ClaudeToolDescriptor {
    fn from_ai_tool_definition(ai_tool_definition: IAToolDefinition) -> Self {
        ClaudeToolDescriptor {
            name: ai_tool_definition.name,
            description: get_optional_description(ai_tool_definition.description),
            input_schema: ObjectSchema::new(ai_tool_definition.arguments),
        }
    }
}
