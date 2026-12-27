use cow_text::{clean, escape_html, single_spaces};
use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::cell::Cell;

/// Counts how often this thread asks for memory.
struct Counting;

thread_local! {
    static REQUESTS: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: everything is passed on to the allocator of the system.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = REQUESTS.try_with(|r| r.set(r.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn requests(work: impl FnOnce()) -> usize {
    let before = REQUESTS.with(Cell::get);
    work();
    REQUESTS.with(Cell::get) - before
}

const CLEAN: &str = "Nice article, thank you! Grüße aus Köln 🦀";

#[test]
fn the_results_are_right() {
    assert_eq!(escape_html("<b>Tom & Jerry</b>"), "&lt;b&gt;Tom &amp; Jerry&lt;/b&gt;");
    assert_eq!(escape_html("&lt;"), "&amp;lt;", "the & comes from the user, so it is escaped too");
    assert_eq!(escape_html("né <3"), "né &lt;3");
    assert_eq!(single_spaces("a  b   c     d e"), "a b c d e");
    assert_eq!(single_spaces("  a  "), " a ");
    assert_eq!(clean("1  <  2"), "1 &lt; 2");
    for text in ["", " ", CLEAN] {
        assert_eq!(clean(text), text);
    }
}

#[test]
fn clean_text_is_only_borrowed() {
    for text in ["", " ", CLEAN] {
        assert!(matches!(escape_html(text), Cow::Borrowed(_)), "escape_html copied {text:?}, but nothing had to change");
        assert!(matches!(single_spaces(text), Cow::Borrowed(_)), "single_spaces copied {text:?}, but nothing had to change");
        assert!(matches!(clean(text), Cow::Borrowed(_)), "clean copied {text:?}, but nothing had to change");
    }
}

#[test]
fn clean_text_needs_no_memory_at_all() {
    let count = requests(|| {
        clean(CLEAN);
    });
    assert_eq!(count, 0, "a clean text should not need any memory on the heap, not even for a moment");
}

#[test]
fn a_second_repair_that_is_not_needed_costs_nothing() {
    // `replace` and growing strings may ask for memory a few times. What counts
    // is that `clean` needs no more than the one repair that has work to do.
    let spaces = "two  spaces in a text without any other problem";
    let alone = requests(|| {
        single_spaces(spaces);
    });
    let both = requests(|| {
        clean(spaces);
    });
    assert_eq!(both, alone, "`clean` copied the text again, although escape_html had nothing to do");

    let html = "a < b in a text without any other problem";
    let alone = requests(|| {
        escape_html(html);
    });
    let both = requests(|| {
        clean(html);
    });
    assert_eq!(both, alone, "`clean` copied the text again, although single_spaces had nothing to do");
}
