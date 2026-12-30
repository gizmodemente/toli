//! How the doc comment of a function becomes the descriptions of a tool.

use toli::{IATool, IAToolDefinition, tool};

/// First line
/// second line.
///
#[tool]
pub fn two_lines() {}

/// Has examples.
///
/// # Examples
/// Not part of the description.
#[tool]
pub fn with_examples() {}

/// Has panics.
///
/// # Panics
/// Not part of the description.
#[tool]
pub fn with_panics() {}

/// Has errors.
///
/// # Errors
/// Not part of the description.
#[tool]
pub fn with_errors() {}

/// Has safety notes.
///
/// # Safety
/// Not part of the description.
#[tool]
pub fn with_safety() {}

/// Has parameters after an ignored section.
///
/// # Examples
/// Not part of the description.
///
/// Parameters:
/// - a: The number.
#[tool]
pub fn parameters_after_section(a: u8) -> u8 {
    a
}

/// Mixes.
///
/// Parameters:
/// - a : ratio 1:2
#[tool]
pub fn colons(a: u8) -> u8 {
    a
}

/// Documents an argument that does not exist.
///
/// Parameters:
/// - ghost: Not an argument.
#[tool]
pub fn unknown_parameter(a: u8) -> u8 {
    a
}

/// Lists errors after the parameters.
///
/// Parameters:
/// - a: First.
///
/// # Errors
/// - b: Not a description of b.
#[tool]
pub fn list_in_errors(a: u8, b: u8) -> u8 {
    a.max(b)
}

fn argument_description(definition: &IAToolDefinition, name: &str) -> String {
    definition.arguments[name].description.clone()
}

#[test]
fn joins_description_lines_with_one_space() {
    let description = TwoLinesTool.get_description().description;

    assert_eq!(description, "First line second line.");
}

#[test]
fn leaves_examples_section_out_of_the_description() {
    let description = WithExamplesTool.get_description().description;

    assert_eq!(description, "Has examples.");
}

#[test]
fn leaves_panics_section_out_of_the_description() {
    let description = WithPanicsTool.get_description().description;

    assert_eq!(description, "Has panics.");
}

#[test]
fn leaves_errors_section_out_of_the_description() {
    let description = WithErrorsTool.get_description().description;

    assert_eq!(description, "Has errors.");
}

#[test]
fn leaves_safety_section_out_of_the_description() {
    let description = WithSafetyTool.get_description().description;

    assert_eq!(description, "Has safety notes.");
}

#[test]
fn reads_parameters_after_an_ignored_section() {
    let definition = ParametersAfterSectionTool.get_description();

    assert_eq!(argument_description(&definition, "a"), "The number.");
}

#[test]
fn splits_parameter_at_the_first_colon_and_trims_the_name() {
    let definition = ColonsTool.get_description();

    assert_eq!(argument_description(&definition, "a"), "ratio 1:2");
}

#[test]
fn adds_no_argument_for_an_unknown_parameter_name() {
    let definition = UnknownParameterTool.get_description();

    let names: Vec<&String> = definition.arguments.keys().collect();
    assert_eq!(names, ["a"]);
}

#[test]
fn ignores_list_items_of_a_later_ignored_section() {
    let definition = ListInErrorsTool.get_description();

    assert_eq!(argument_description(&definition, "b"), "B");
}
