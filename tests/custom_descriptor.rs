//! A `ToolSet` with a descriptor type of the user.

use serde::Serialize;
use toli::{IADescriptor, IAToolDefinition, ToolSet, tool};

#[derive(Clone, Serialize)]
struct Summary {
    name: String,
    description: String,
    argument_names: Vec<String>,
}

impl IADescriptor for Summary {
    fn from_ai_tool_definition(definition: IAToolDefinition) -> Self {
        Summary {
            name: definition.name,
            description: definition.description,
            argument_names: definition.arguments.into_keys().collect(),
        }
    }
}

/// Shouts a word.
#[tool]
pub fn shout(word: String) -> String {
    word.to_uppercase()
}

#[test]
fn default_tool_set_returns_the_descriptor_built_from_the_definition() {
    let mut tools: ToolSet<Summary> = ToolSet::default();
    tools.add_tool(ShoutTool);

    let descriptors = tools.get_tools();

    assert_eq!(descriptors.len(), 1);
    assert_eq!(descriptors[0].name, "shout");
    assert_eq!(descriptors[0].description, "Shouts a word.");
    assert_eq!(descriptors[0].argument_names, ["word"]);
}
