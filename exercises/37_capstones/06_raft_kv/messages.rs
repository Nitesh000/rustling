//! The types that all parts share. There is nothing to do in this file.

/// The nodes have the numbers 0, 1, 2, ...
pub type NodeId = usize;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Get {
        key: String,
    },
    Put {
        key: String,
        value: String,
    },
    /// Adds text to the end of the value. A missing value counts as empty.
    Append {
        key: String,
        text: String,
    },
}

/// A client gives each of its commands a number that grows by one. If it gets
/// no answer, it sends the same request again, maybe to another node.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub client: u64,
    pub number: u64,
    pub command: Command,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The term of the leader that has created the entry. Two entries with the
    /// same index and the same term are always the same entry.
    pub term: u64,
    /// `None` for the entry that each new leader begins with.
    pub request: Option<Request>,
}

/// What a node must store safely before it sends its next message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Disk {
    /// The highest term this node has seen.
    pub term: u64,
    /// Who got our vote in this term.
    pub voted_for: Option<NodeId>,
    pub log: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// "Please vote for me." With the last entry of the candidate's log.
    RequestVote {
        term: u64,
        last_index: u64,
        last_term: u64,
    },
    Vote {
        term: u64,
        granted: bool,
    },
    /// Entries from the leader. Without entries it is a heartbeat.
    Append {
        term: u64,
        /// Index and term of the entry in front of `entries`.
        prev_index: u64,
        prev_term: u64,
        entries: Vec<Entry>,
        /// The highest committed index of the leader.
        commit: u64,
    },
    /// `index` with success: the last entry that is surely the same as in the
    /// leader's log. Without success: where the leader should try again.
    AppendReply {
        term: u64,
        success: bool,
        index: u64,
    },
}

impl Message {
    pub fn term(&self) -> u64 {
        match self {
            Message::RequestVote { term, .. }
            | Message::Vote { term, .. }
            | Message::Append { term, .. }
            | Message::AppendReply { term, .. } => *term,
        }
    }
}
