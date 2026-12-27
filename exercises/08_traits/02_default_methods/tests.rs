use default_methods::{Channel, Email, Pager, Sms};

/// This is how the rest of the app sees a channel: only through the trait.
fn sent_length(channel: &impl Channel, text: &str) -> usize {
    channel.prepare(text).chars().count()
}

#[test]
fn email_keeps_the_default() {
    assert_eq!(sent_length(&Email, &"x".repeat(5000)), 1000, "email has no rule of its own");
    assert_eq!(Email.name(), "email");
}

#[test]
fn a_text_message_is_cut_to_160() {
    assert_eq!(sent_length(&Sms, &"é".repeat(5000)), 160, "`prepare` must use the limit of Sms, not the default of the trait");
    assert_eq!(Channel::max_chars(&Sms), 160, "this asks the trait `Channel` for the limit");
}

#[test]
fn a_pager_is_limited_by_its_display() {
    assert_eq!(sent_length(&Pager { display_size: 12 }, "Server 7 is on fire"), 12, "the limit is the size of this pager's display");
    assert_eq!(Channel::max_chars(&Pager { display_size: 20 }), 20);
}

#[test]
fn short_texts_stay_as_they_are() {
    assert_eq!(Sms.prepare("ok"), "ok");
}
