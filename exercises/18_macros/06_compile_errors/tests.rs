use compile_errors::Getters;

// The same file as in the macro crate, but compiled as a normal module. Most
// macro crates are tested like this.
#[path = "macros/expand.rs"]
mod expand;

/// Runs the macro on some code. Returns (what is underlined, message) for each
/// error.
fn errors(code: &str) -> Vec<(String, String)> {
    let input = syn::parse_str(code).expect("the test contains valid Rust");
    match expand::expand(input) {
        Ok(output) => panic!("no error for `{code}`. The macro wrote: {output}"),
        Err(all) => all
            .into_iter()
            .map(|err| (err.span().source_text().unwrap_or_default(), err.to_string()))
            .collect(),
    }
}

fn pair(place: &str, message: &str) -> (String, String) {
    (place.to_string(), message.to_string())
}

const UNKNOWN: &str = "unknown option, expected `skip` or `rename`";
const BAD_NAME: &str = "this is not a valid name for a method";

#[derive(Getters)]
struct User<'a, T> {
    name: &'a str,
    #[getter(rename = "tag_list")]
    tags: Vec<T>,
    #[getter(skip)]
    password: String,
}

impl<T> User<'_, T> {
    /// No clash with a getter, because the field is skipped.
    fn password(&self) -> usize {
        self.password.len()
    }
}

#[test]
fn correct_code_still_works() {
    let user = User { name: "ana", tags: vec![1, 2], password: "secret".into() };
    assert_eq!(*user.name(), "ana");
    assert_eq!(user.tag_list(), &[1, 2]);
    assert_eq!(user.password(), 6);
}

#[test]
fn enums_and_unions_are_refused() {
    let message = "Getters works only for structs";
    assert_eq!(errors("enum Color { Red, Green }"), [pair("Color", message)]);
    assert_eq!(errors("union Bits { a: u32, b: f32 }"), [pair("Bits", message)]);
}

#[test]
fn tuple_structs_are_refused() {
    let found = errors("struct Point(i32, i32);");
    assert_eq!(found, [pair("(i32, i32)", "Getters needs named fields")]);
}

#[test]
fn a_typo_in_an_option_is_underlined() {
    let found = errors("struct User { #[getter(skpi)] password: String }");
    assert_eq!(found, [pair("skpi", UNKNOWN)]);
}

#[test]
fn a_bad_method_name_is_underlined() {
    for name in ["1st", "", "two words", "fn"] {
        let code = format!("struct Race {{ #[getter(rename = \"{name}\")] winner: String }}");
        assert_eq!(errors(&code), [pair(&format!("\"{name}\""), BAD_NAME)]);
    }
}

#[test]
fn all_fields_are_checked() {
    let found = errors(
        r#"struct User {
            #[getter(skpi)] password: String,
            name: String,
            #[getter(rename = "e mail")] mail: String,
            #[getter(hide)] age: u8,
        }"#,
    );
    let expected = [pair("skpi", UNKNOWN), pair("\"e mail\"", BAD_NAME), pair("hide", UNKNOWN)];
    assert_eq!(found, expected, "report every field, so that people can repair all in one go");
}
