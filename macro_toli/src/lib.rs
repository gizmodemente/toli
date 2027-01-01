//! # macro_toli
//!
//! `macro_toli` is a procedural macro crate that provides the `#[tool]` and `#[async_tool]`
//! attribute macros. They define AI tools by generating the `IATool` or `IAAsyncTool`
//! implementation for a Rust function. Use them through the re-exports of the `toli` crate.
//!
//! They handle:
//! - Parsing function signatures to determine tool arguments and their types.
//! - Extracting documentation comments to use as tool and argument descriptions.
//! - Generating a struct that implements the matching trait.
//! - Converting the arguments, received as a JSON `String`, into the types of the function.
//!
use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote, quote_spanned};
use std::collections::HashMap;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{
    Expr, FnArg, GenericArgument, Ident, ItemFn, Lit, LitStr, Meta, Pat, PatType, PathArguments,
    ReturnType, Type, parse_macro_input,
};

// Helper function to format snake_case to "Capitalized words with spaces"
fn format_name_for_description(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => {
            f.to_uppercase().collect::<String>() + { c.map(|l| if l == '_' { ' ' } else { l }) }
                .collect::<String>()
                .as_str()
        }
    }
}

/// Returns the name without the `r#` prefix of raw identifiers, as the model must see it.
fn plain_name(ident: &Ident) -> String {
    ident.unraw().to_string()
}

/// Generates the UpperCamelCase struct name from a snake_case function name.
fn generate_tool_struct_name(fn_name: &syn::Ident) -> syn::Ident {
    let tool_struct_name_str = plain_name(fn_name)
        .split('_')
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<String>();
    format_ident!("{}Tool", tool_struct_name_str)
}

/// Parses function documentation comments to extract the function description and argument descriptions.
fn parse_function_docs(
    input_fn: &ItemFn,
    fn_name: &syn::Ident,
) -> (LitStr, HashMap<String, String>) {
    let mut full_doc_comment = String::new();
    for attr in &input_fn.attrs {
        if attr.path().is_ident("doc") {
            if let Meta::NameValue(nv) = &attr.meta {
                if let Expr::Lit(expr_lit) = &nv.value {
                    if let Lit::Str(lit_str) = &expr_lit.lit {
                        full_doc_comment.push_str(&lit_str.value());
                        full_doc_comment.push('\n');
                    }
                }
            }
        }
    }

    let mut fn_description_lines = Vec::new();
    let mut arg_descriptions_map: HashMap<String, String> = HashMap::new();

    let ignorable_headers = ["# Examples", "# Panics", "# Errors", "# Safety"];

    let mut current_section_is_ignorable = false;
    let mut in_parameters_section = false;

    for line in full_doc_comment.lines() {
        let trimmed_line = line.trim();

        if ignorable_headers
            .iter()
            .any(|&header| trimmed_line.starts_with(header))
        {
            current_section_is_ignorable = true;
            continue;
        }

        if trimmed_line.starts_with("Parameters:") {
            in_parameters_section = true;
            current_section_is_ignorable = false;
            continue;
        }

        if current_section_is_ignorable {
            continue;
        }

        if in_parameters_section {
            if let Some(rest_after_dash) = trimmed_line.strip_prefix("- ") {
                if let Some(colon_idx) = rest_after_dash.find(':') {
                    let arg_name_str = rest_after_dash[..colon_idx].trim();
                    let arg_desc_str = rest_after_dash[colon_idx + 1..].trim();
                    arg_descriptions_map.insert(arg_name_str.to_string(), arg_desc_str.to_string());
                }
            }
        } else {
            if !trimmed_line.is_empty() {
                fn_description_lines.push(trimmed_line.to_string());
            }
        }
    }

    let fn_description = fn_description_lines.join(" ");
    let fn_description = if fn_description.is_empty() {
        format_name_for_description(&plain_name(fn_name))
    } else {
        fn_description
    };
    let fn_description_literal = LitStr::new(&fn_description, Span::call_site());

    (fn_description_literal, arg_descriptions_map)
}

/// Returns the name and type of every typed argument of the function.
fn typed_arguments(input_fn: &ItemFn) -> syn::Result<Vec<(&Ident, &Type)>> {
    input_fn
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Typed(pat_type) => Some(name_and_type(pat_type)),
            FnArg::Receiver(_) => None,
        })
        .collect()
}

fn name_and_type(pat_type: &PatType) -> syn::Result<(&Ident, &Type)> {
    match &*pat_type.pat {
        Pat::Ident(pat_ident) => Ok((&pat_ident.ident, &pat_type.ty)),
        pattern => Err(syn::Error::new_spanned(
            pattern,
            "Unsupported argument pattern",
        )),
    }
}

/// Returns a variable of the generated code. Its span hides it from user code, so it cannot
/// clash with a function of the same name.
fn hidden_variable(name: &str) -> Ident {
    Ident::new(name, Span::mixed_site())
}

/// Returns the parameter of `call` that receives the JSON text.
fn json_input_variable() -> Ident {
    hidden_variable("json_string_args")
}

/// Returns the variable that holds the parsed arguments.
fn parsed_arguments_variable() -> Ident {
    hidden_variable("args")
}

/// Generates the expression that reads one argument of the original function.
fn call_argument(name: &Ident, ty: &Type) -> TokenStream2 {
    let args = parsed_arguments_variable();
    let name = plain_name(name);
    // The span of the user's type makes unsupported type errors point at it.
    quote_spanned! {ty.span()=> #args.get::<#ty>(#name)? }
}

/// Generates the body of the `call` method.
fn call_body(input_fn: &ItemFn, arguments: &[(&Ident, &Type)], kind: ToolKind) -> TokenStream2 {
    let fn_name = &input_fn.sig.ident;
    let call_arguments = arguments.iter().map(|(name, ty)| call_argument(name, ty));
    let await_call = match kind {
        ToolKind::Sync => quote! {},
        ToolKind::Async => quote! { .await },
    };
    // Without arguments the input is still validated, but binding it would be unused.
    let binding = if arguments.is_empty() {
        quote! {}
    } else {
        let args = parsed_arguments_variable();
        quote! { let #args = }
    };

    let json_input = json_input_variable();
    let function_call = quote! { #fn_name(#(#call_arguments),*) #await_call };
    let result = call_result(function_call, &input_fn.sig.output);

    quote! {
        #binding toli::ToolArguments::parse(&#json_input)?;
        #result
    }
}

/// Generates the result of `call`. The error of a function that returns a `Result` becomes a
/// `toli::ToolError`.
fn call_result(function_call: TokenStream2, output: &ReturnType) -> TokenStream2 {
    match output {
        ReturnType::Type(_, ty) if result_value_type(ty).is_some() => {
            let error = hidden_variable("error");
            // Errors about an unsupported `E` point at the user's type, but lints still see
            // the conversion as generated code.
            let span = Span::mixed_site().located_at(ty.span());
            let conversion = quote_spanned! {span=> #error.into() };
            quote! { #function_call.map_err(|#error| toli::ToolError::ToolFailed(#conversion)) }
        }
        _ => quote! { Ok(#function_call) },
    }
}

/// Returns `T` if the type is written as `Result<T, ...>`, with any path before `Result`.
/// Aliases with another name are not recognized.
fn result_value_type(ty: &Type) -> Option<&Type> {
    let type_path = match ty {
        Type::Path(type_path) => type_path,
        // A type that comes from a `macro_rules!` parameter is wrapped in an invisible group.
        Type::Group(group) => return result_value_type(&group.elem),
        _ => return None,
    };
    let segment = type_path.path.segments.last()?;
    if segment.ident != "Result" {
        return None;
    }
    let PathArguments::AngleBracketed(generics) = &segment.arguments else {
        return None;
    };
    generics.args.iter().find_map(|argument| match argument {
        GenericArgument::Type(value_type) => Some(value_type),
        _ => None,
    })
}

/// Generates the `(name, toli::IAArgument)` entry that describes one argument.
fn argument_definition(
    name: &Ident,
    ty: &Type,
    descriptions: &HashMap<String, String>,
) -> TokenStream2 {
    let name = plain_name(name);
    let description = descriptions
        .get(&name)
        .cloned()
        .unwrap_or_else(|| format_name_for_description(&name));
    let arg_type = quote_spanned! {ty.span()=> <#ty as toli::ToolArgument>::argument_type() };
    let required = quote_spanned! {ty.span()=> <#ty as toli::ToolArgument>::REQUIRED };

    quote! {
        (#name.to_string(), toli::IAArgument {
            name: #name.to_string(),
            description: #description.to_string(),
            arg_type: #arg_type,
            required: #required,
        })
    }
}

/// Determines the type of the value that the tool returns: `T` for a `Result<T, E>`.
fn get_original_return_type(input_fn: &ItemFn) -> TokenStream2 {
    match &input_fn.sig.output {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => {
            let value_type = result_value_type(ty).unwrap_or(ty);
            quote! { #value_type }
        }
    }
}

/// The kind of trait that a tool implements.
#[derive(Clone, Copy)]
enum ToolKind {
    Sync,
    Async,
}

/// Generates the original function, its tool struct and the trait implementation.
fn expand_tool(input_fn: &ItemFn, kind: ToolKind) -> syn::Result<TokenStream2> {
    let fn_name = &input_fn.sig.ident;
    let tool_name = plain_name(fn_name);
    let tool_struct_name = generate_tool_struct_name(fn_name);
    let (fn_description_literal, arg_descriptions_map) = parse_function_docs(input_fn, fn_name);
    let arguments = typed_arguments(input_fn)?;
    let argument_definitions = arguments
        .iter()
        .map(|(name, ty)| argument_definition(name, ty, &arg_descriptions_map));
    let original_return_type = get_original_return_type(input_fn);
    let body = call_body(input_fn, &arguments, kind);
    let json_input = json_input_variable();
    let struct_doc = format!("Tool that calls the `{tool_name}` function.");
    let (trait_header, asyncness) = match kind {
        ToolKind::Sync => (quote! { impl toli::IATool }, quote! {}),
        ToolKind::Async => (
            quote! { #[toli::async_trait] impl toli::IAAsyncTool },
            quote! { async },
        ),
    };

    Ok(quote! {
        #input_fn
        #[doc = #struct_doc]
        pub struct #tool_struct_name;

        #trait_header for #tool_struct_name {
            type OriginalReturnType = #original_return_type;

            #asyncness fn call(
                &self,
                #json_input: String,
            ) -> std::result::Result<Self::OriginalReturnType, toli::ToolError> {
                #body
            }

            fn get_description(&self) -> toli::IAToolDefinition {
                toli::IAToolDefinition {
                    name: #tool_name.to_string(),
                    description: #fn_description_literal.to_string(),
                    arguments: std::collections::HashMap::from([#(#argument_definitions),*]),
                }
            }
        }
    })
}

/// Attribute macro to transform a standard Rust function into an AI tool.
///
/// This macro automatically generates a new struct that implements the `toli::IATool` trait,
/// allowing the function to be exposed and called by AI models.
///
/// # Usage
/// Apply `#[tool]` to a function. The argument types
/// must implement `toli::ToolArgument`: `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`,
/// `f64`, `bool`, `String`, and `Vec<T>` or `Option<T>` of a supported type. The return type
/// must implement `serde::Serialize` to be registered in a `toli::ToolSet`. It must also be
/// a public type, because the generated struct is public and exposes it.
///
/// A function can return `Result<T, E>`: the tool then returns `T`, and these rules for the
/// return type apply to `T`. `E` must convert into `Box<dyn std::error::Error + Send + Sync>`,
/// as `String`, `&'static str` and error types do, and it is returned as
/// `toli::ToolError::ToolFailed`. Its message reaches the model, so it must not hold secrets.
///
/// Limitation: the macro only sees the name of the return type, so it treats any
/// `Result<T, ...>` as the standard `Result`:
/// - Your own generic type named `Result`, different from the standard one, does not compile.
/// - An alias named `Result` must have the type of the `Ok` value as its first parameter.
/// - An alias with another name is not recognized: the whole `Result` is the value of the tool,
///   and its error arrives as a successful result.
///
/// Documentation comments (`///`) on the function will be used as the tool's description.
/// Argument descriptions can be provided within the function's doc comment under a
/// "Parameters:" section, e.g.:
///
/// ```ignore
/// /// This is a tool that adds two numbers.
/// ///
/// /// Parameters:
/// /// - a: The first number to add.
/// /// - b: The second number to add.
/// #[tool]
/// pub fn add_numbers(a: i32, b: i32) -> i32 {
///     a + b
/// }
/// ```
///
/// For optional arguments, use `Option<T>` in the function signature. The `required`
/// field in the tool's argument description will automatically be set to `false`.
///
/// # Generated Code
/// For a function like `add_numbers(a: i32, b: i32) -> i32`, the macro will generate:
/// - The original `add_numbers` function.
/// - A new struct named `AddNumbersTool`.
/// - An `impl toli::IATool for AddNumbersTool` block, which:
///   - Implements `call` to parse a JSON `String` into native types,
///     call `add_numbers`, and return its result or a `toli::ToolError`.
///   - Implements `get_description` to provide `toli::IAToolDefinition` based on
///     the function's name, doc comments, and argument types.
///
/// # Errors
/// The macro reports a compile error for unsupported argument patterns, and the compiler
/// reports one for argument types that do not implement `toli::ToolArgument`.
///
/// The generated `call` returns `Result<_, toli::ToolError>`, with an error if the input is
/// not a valid JSON object, a required argument is missing or `null`, or a value cannot be
/// converted to its expected type. It is also an error if the function returns one.
#[proc_macro_attribute]
pub fn tool(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);

    expand_tool(&input_fn, ToolKind::Sync)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Attribute macro to transform an asynchronous Rust function into an AI tool.
///
/// This macro automatically generates a new struct that implements the `toli::IAAsyncTool` trait,
/// allowing the async function to be exposed and called by AI models.
///
/// # Usage
/// Apply `#[async_tool]` to an `async` function. The argument types
/// must implement `toli::ToolArgument`: `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`,
/// `f64`, `bool`, `String`, and `Vec<T>` or `Option<T>` of a supported type. The return type
/// must implement `serde::Serialize` to be registered in a `toli::ToolSet`. It must also be
/// a public type, because the generated struct is public and exposes it.
///
/// A function can return `Result<T, E>`: the tool then returns `T`, and these rules for the
/// return type apply to `T`. `E` must convert into `Box<dyn std::error::Error + Send + Sync>`,
/// as `String`, `&'static str` and error types do, and it is returned as
/// `toli::ToolError::ToolFailed`. Its message reaches the model, so it must not hold secrets.
///
/// Limitation: the macro only sees the name of the return type, so it treats any
/// `Result<T, ...>` as the standard `Result`:
/// - Your own generic type named `Result`, different from the standard one, does not compile.
/// - An alias named `Result` must have the type of the `Ok` value as its first parameter.
/// - An alias with another name is not recognized: the whole `Result` is the value of the tool,
///   and its error arrives as a successful result.
///
/// Documentation comments (`///`) on the function will be used as the tool's description.
/// Argument descriptions can be provided within the function's doc comment under a
/// "Parameters:" section, e.g.:
///
/// ```ignore
/// /// This is an async tool that fetches data.
/// ///
/// /// Parameters:
/// /// - query: The search query.
/// #[async_tool]
/// pub async fn fetch_data(query: String) -> String {
///     // Simulate an async operation
///     tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
///     format!("Data for: {}", query)
/// }
/// ```
///
/// For optional arguments, use `Option<T>` in the function signature. The `required`
/// field in the tool's argument description will automatically be set to `false`.
///
/// # Generated Code
/// For an async function like `fetch_data(query: String) -> String`, the macro will generate:
/// - The original `fetch_data` async function.
/// - A new struct named `FetchDataTool`.
/// - An `impl toli::IAAsyncTool for FetchDataTool` block, which:
///   - Implements `call` to parse a JSON `String` into native types,
///     `await` the call to `fetch_data`, and return its result or a `toli::ToolError`.
///   - Implements `get_description` to provide `toli::IAToolDefinition` based on
///     the function's name, doc comments, and argument types.
///
/// # Errors
/// The macro reports a compile error for unsupported argument patterns, and the compiler
/// reports one for argument types that do not implement `toli::ToolArgument`.
///
/// The generated `call` returns `Result<_, toli::ToolError>`, with an error if the input is
/// not a valid JSON object, a required argument is missing or `null`, or a value cannot be
/// converted to its expected type. It is also an error if the function returns one.
#[proc_macro_attribute]
pub fn async_tool(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);

    expand_tool(&input_fn, ToolKind::Async)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[cfg(test)]
mod tests {
    use super::format_name_for_description;

    #[test]
    fn test_format_name_for_description_simple_snake_case() {
        assert_eq!(format_name_for_description("add_values"), "Add values");
    }

    #[test]
    fn test_format_name_for_description_single_word() {
        assert_eq!(format_name_for_description("hello"), "Hello");
    }

    #[test]
    fn test_format_name_for_description_multiple_underscores() {
        assert_eq!(
            format_name_for_description("some_long_name_with_numbers_123"),
            "Some long name with numbers 123"
        );
    }

    #[test]
    fn test_format_name_for_description_leading_trailing_underscores() {
        assert_eq!(
            format_name_for_description("_test_function_"),
            "_test function "
        );
    }

    #[test]
    fn test_format_name_for_description_empty_string() {
        assert_eq!(format_name_for_description(""), "");
    }

    #[test]
    fn test_format_name_for_description_already_formatted() {
        assert_eq!(
            format_name_for_description("Already formatted"),
            "Already formatted"
        );
    }
}
