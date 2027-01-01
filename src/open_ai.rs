//! Tool descriptions in the function calling format of OpenAI.

use crate::json_schema::{ObjectSchema, get_optional_description};
use crate::{IADescriptor, IAToolDefinition};
use serde::{Deserialize, Serialize};

/// Represents a function tool in the OpenAI format, which has become a de facto standard
/// for Large Language Models (LLMs). This structure is used to describe functions
/// that an AI model can call, including their name, description, and parameters
/// defined using JSON Schema.
#[derive(Debug, Serialize, Deserialize)]
pub struct OpenAIFunctionTool {
    #[serde(rename = "type")]
    tool_type: String,
    function: OpenAIToolDescriptor,
}

impl OpenAIFunctionTool {
    pub fn new(descriptor: OpenAIToolDescriptor) -> Self {
        OpenAIFunctionTool {
            tool_type: "function".to_string(),
            function: descriptor,
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OpenAIToolDescriptor {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parameters: Option<ObjectSchema>,
}

impl IADescriptor for OpenAIToolDescriptor {
    fn from_ai_tool_definition(ai_tool_definition: IAToolDefinition) -> Self {
        let parameters = if ai_tool_definition.arguments.is_empty() {
            None
        } else {
            Some(ObjectSchema::new(ai_tool_definition.arguments))
        };

        OpenAIToolDescriptor {
            name: ai_tool_definition.name,
            description: get_optional_description(ai_tool_definition.description),
            parameters,
        }
    }
}
