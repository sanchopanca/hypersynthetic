//! Where a tag name ends. A custom element's name is words and numbers joined by `-`
//! and `.`, and in HTML whitespace ends it: `<x -b>` is the element `x` with the
//! attribute `-b`. Tokens carry no whitespace, so their positions tell.

use hypersynthetic::prelude::*;

#[test]
fn test_dots_in_custom_element_names() {
    let result = html! {
        <x-a.b></x-a.b>
        <x-1.5.2 />
        <my-widget.v2 />
    };
    assert_eq!(
        result.to_string(),
        "<x-a.b></x-a.b><x-1.5.2></x-1.5.2><my-widget.v2></my-widget.v2>"
    );
}

#[test]
fn test_whitespace_before_punctuation_ends_a_tag_name() {
    let result = html! {
        <x -b></x>
        <x-a .b></x-a>
    };
    assert_eq!(result.to_string(), "<x -b></x><x-a .b></x-a>");
}

#[test]
fn test_hyphens_anywhere_after_the_first_letter() {
    let result = html! {
        <x--a />
        <x-></x->
    };
    assert_eq!(result.to_string(), "<x--a></x--a><x-></x->");
}

// In a `macro_rules!` macro, the parts of a name can be written in different places:
// the words from the call, the rest from the macro. Their positions say nothing about
// whitespace, so the name stays in one piece.
macro_rules! custom {
    ($first:ident, $second:ident) => {
        html! { <$first-$second></$first-$second> }
    };
}

macro_rules! icon {
    ($name:ident) => {
        html! { <icon-$name /> }
    };
}

#[test]
fn test_tag_names_put_together_by_macro_rules() {
    assert_eq!(custom!(x, y).to_string(), "<x-y></x-y>");
    assert_eq!(icon!(home).to_string(), "<icon-home></icon-home>");
}

// Through a path, a macro can be used above the place it's written. The positions of
// `$name` and `-icon` are then in order, with lines between them.
#[test]
fn test_tag_names_put_together_by_a_macro_written_below() {
    assert_eq!(
        later::suffixed!(home).to_string(),
        "<home-icon></home-icon>"
    );
}

mod later {
    macro_rules! suffixed {
        ($name:ident) => {
            hypersynthetic::html! { <$name-icon /> }
        };
    }
    pub(crate) use suffixed;
}
