// notes_api: Project: a notes service
//
// Time to put the chapter together: a service with all the parts of a real one.
// The storage is a map in memory. In a real service it would be a database, and
// the rest would look the same.
//
// The hard part of editing is two people at once. Ada and Bob both open note 1.
// Ada saves. Then Bob saves, and Ada's text is gone without a trace. This is
// called a "lost update". The cure: every note has a version, and whoever saves
// says which version they have seen. If it is old, the answer is 409 Conflict,
// and the client can show both texts.
//
// YOUR TASK: write `app`. A note looks like this in JSON:
//
//     {"id": 1, "title": "Milk", "text": "2 liters", "version": 1}
//
//   POST   /notes       body {title, text}. `text` may be missing and is "" then.
//                       201, the note, and the header `location: /notes/<id>`.
//                       Ids are 1, 2, 3, ... and are never used again.
//   GET    /notes       {"notes": [...], "next": <id> or null}, sorted by id.
//                       `?after=<id>` skips all ids up to this one, `?limit=<n>`
//                       is the page size: 20 if missing, and never more than 100.
//                       `next` is the last id of this page if there are more
//                       notes behind it, so the client can ask `?after=<next>`.
//   GET    /notes/{id}  the note
//   PATCH  /notes/{id}  body {version, title?, text?}. Changes what is given and
//                       adds 1 to the version. 409 if `version` isn't the current
//                       one, and then nothing changes. Answers with the new note.
//   DELETE /notes/{id}  204 without a body
//
// Titles are trimmed, and must have 1 to 80 characters (not bytes) after that,
// both in POST and in PATCH. Bodies above 16 KiB are refused with a 413.
//
// Every error is JSON: {"error": "<code>"} with one of these codes:
//   404 not_found       no such note, or no such path
//   409 conflict        an old version
//   422 invalid_title
//   bad_body            with the status of axum's JsonRejection (400, 413, 415, 422)
//
// Check it:  cargo run -- check notes_api
// Stuck?     cargo run -- hint notes_api

use axum::Router;

// Plan the types first: Note, NewNote, Change, Page, ApiError, and a store.

pub fn app() -> Router {
    todo!("the notes service")
}
