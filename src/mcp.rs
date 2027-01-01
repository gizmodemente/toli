//! Tool descriptions in the format of the Model Context Protocol (MCP).

use crate::json_schema::{ObjectSchema, get_optional_description};
use crate::{IADescriptor, IAToolDefinition};
use serde::{Deserialize, Serialize};

/// Describes a tool in the format of the Model Context Protocol (MCP).
/// It goes in the `tools` array of a `tools/list` result as is, without an envelope.
///
/// Names should have 1 to 128 ASCII letters, digits, `_`, `-` and `.`,
/// which `toli` does not check.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct McpToolDescriptor {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    input_schema: ObjectSchema,
}

impl IADescriptor for McpToolDescriptor {
    fn from_ai_tool_definition(ai_tool_definition: IAToolDefinition) -> Self {
        McpToolDescriptor {
            name: ai_tool_definition.name,
            description: get_optional_description(ai_tool_definition.description),
            input_schema: ObjectSchema::new(ai_tool_definition.arguments),
        }
    }
}
