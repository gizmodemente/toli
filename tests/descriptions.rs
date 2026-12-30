//! The definition of a tool, as returned by `get_description`.

use toli::{ArgumentType, IAArgument, IAAsyncTool, IATool, async_tool, tool};

/// Books a table.
///
/// Parameters:
/// - guest_name: Who the table is for.
/// - seats: Number of seats.
#[tool]
pub fn book_table(guest_name: String, seats: u8, notes: Option<String>, tags: Vec<i32>) -> String {
    format!("{guest_name} {seats} {notes:?} {tags:?}")
}

#[async_tool]
pub async fn find_user(user_id: Option<u64>) -> Option<u64> {
    user_id
}

fn argument(name: &str) -> IAArgument {
    BookTableTool
        .get_description()
        .arguments
        .remove(name)
        .expect("the argument is described")
}

#[test]
fn takes_name_and_description_from_the_function() {
    let definition = BookTableTool.get_description();

    assert_eq!(definition.name, "book_table");
    assert_eq!(definition.description, "Books a table.");
    assert_eq!(definition.arguments.len(), 4);
}

#[test]
fn describes_documented_required_argument() {
    let guest_name = argument("guest_name");

    assert_eq!(guest_name.name, "guest_name");
    assert_eq!(guest_name.description, "Who the table is for.");
    assert_eq!(guest_name.arg_type, ArgumentType::Text);
    assert!(guest_name.required);
}

#[test]
fn describes_optional_argument_with_its_inner_type() {
    let notes = argument("notes");

    assert_eq!(notes.arg_type, ArgumentType::Text);
    assert!(!notes.required);
}

#[test]
fn describes_list_argument_with_its_element_type() {
    let tags = argument("tags");

    assert_eq!(
        tags.arg_type,
        ArgumentType::Vec(Box::new(ArgumentType::I32))
    );
    assert!(tags.required);
}

#[test]
fn gives_undocumented_argument_a_description_from_its_name() {
    assert_eq!(argument("notes").description, "Notes");
}

#[test]
fn describes_async_tool_without_doc_comment() {
    let mut definition = FindUserTool.get_description();
    let user_id = definition.arguments.remove("user_id").unwrap();

    assert_eq!(definition.description, "Find user");
    assert_eq!(user_id.description, "User id");
    assert_eq!(user_id.arg_type, ArgumentType::U64);
    assert!(!user_id.required);
}
