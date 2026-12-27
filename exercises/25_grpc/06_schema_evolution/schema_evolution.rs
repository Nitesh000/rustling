// schema_evolution: Project: may we ship this .proto?
//
// Services are never updated all at the same moment. For a while, old programs
// read messages from new ones, and new programs read what old ones have stored
// for years. So a .proto file may grow, but these changes break somebody:
//
//   - A field is removed, and its number is used again later. Old data then has
//     the old value in the new field. So a removed number must be `reserved`:
//         message Order { reserved 3; reserved 5 to 7; string id = 1; }
//   - A number that was `reserved` is used again.
//   - The type of a field changes. Exception: int32, int64, uint32, uint64 and
//     bool have the same bytes, so a change between these is allowed.
//   - `repeated` is added or taken away.
//   - A whole message is removed.
//
// Allowed: new messages, new fields with new numbers, and new names, because
// names are not in the bytes.
//
// Tools like `buf breaking` check this before a merge. YOUR TASK: write such a
// tool. `parse` gives you the content of a .proto file as data:
//
//     file.message_type          the messages: name(), field, reserved_range
//     field.number()             field.r#type (None for messages and enums, then
//     field.label()              field.type_name() has the name)
//     range.start(), range.end() 5 to 7 is 5 and 8: the end is not included
//
// Only the messages at the top level count here, no nested ones. Sort the
// result by message, then by number (`Breaking` can be sorted already), and
// report each number at most once per message.
//
// Check it:  cargo run -- check schema_evolution
// Stuck?     cargo run -- hint schema_evolution

use protox::Error;
use protox::file::File;
use protox::prost_reflect::prost_types::FileDescriptorProto;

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
    todo!("compare {} with {} messages", old.message_type.len(), new.message_type.len())
}
