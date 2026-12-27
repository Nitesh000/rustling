// schema_evolution: Project: may we ship this .proto? (one possible solution)

use protox::Error;
use protox::file::File;
use protox::prost_reflect::prost_types::field_descriptor_proto::{Label, Type};
use protox::prost_reflect::prost_types::{
    DescriptorProto, FieldDescriptorProto, FileDescriptorProto,
};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Breaking {
    pub message: String,
    /// None if it is about the whole message.
    pub number: Option<i32>,
    pub problem: Problem,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem {
    MessageRemoved,
    RemovedWithoutReserving,
    ReservedNumberUsed,
    TypeChanged,
    RepeatedChanged,
}

fn parse(source: &str) -> Result<FileDescriptorProto, Error> {
    Ok(File::from_source("schema.proto", source)?.file_descriptor_proto().clone())
}

/// Everything in `new` that breaks programs or data made with `old`.
pub fn breaking_changes(old: &str, new: &str) -> Result<Vec<Breaking>, Error> {
    let (old, new) = (parse(old)?, parse(new)?);
    let mut found = vec![];
    for was in &old.message_type {
        let mut report = |number, problem| {
            found.push(Breaking { message: was.name().to_string(), number, problem });
        };
        let Some(is) = new.message_type.iter().find(|m| m.name() == was.name()) else {
            report(None, Problem::MessageRemoved);
            continue;
        };
        // Fields are found by number. The name is only for people.
        for field in &was.field {
            match is.field.iter().find(|f| f.number() == field.number()) {
                Some(now) => {
                    if let Some(problem) = compare(field, now) {
                        report(Some(field.number()), problem);
                    }
                }
                None if !is_reserved(is, field.number()) => {
                    report(Some(field.number()), Problem::RemovedWithoutReserving);
                }
                None => {}
            }
        }
        // The compiler refuses a number that is reserved in the same file. So
        // look at what the old file had reserved.
        for field in is.field.iter().filter(|f| is_reserved(was, f.number())) {
            report(Some(field.number()), Problem::ReservedNumberUsed);
        }
    }
    found.sort();
    Ok(found)
}

fn is_reserved(message: &DescriptorProto, number: i32) -> bool {
    message.reserved_range.iter().any(|r| (r.start()..r.end()).contains(&number))
}

/// At most one problem per field.
fn compare(was: &FieldDescriptorProto, is: &FieldDescriptorProto) -> Option<Problem> {
    if wire_type(was) != wire_type(is) {
        return Some(Problem::TypeChanged);
    }
    let repeated = |f: &FieldDescriptorProto| f.label() == Label::Repeated;
    (repeated(was) != repeated(is)).then_some(Problem::RepeatedChanged)
}

/// Two fields with the same result can read each other's bytes.
fn wire_type(field: &FieldDescriptorProto) -> (Option<Type>, &str) {
    // Not `field.r#type()`: it returns a default when the type is missing.
    let kind = field.r#type.and_then(|t| Type::try_from(t).ok()).map(|t| match t {
        Type::Int32 | Type::Int64 | Type::Uint32 | Type::Uint64 | Type::Bool => Type::Int64,
        other => other,
    });
    (kind, field.type_name())
}
