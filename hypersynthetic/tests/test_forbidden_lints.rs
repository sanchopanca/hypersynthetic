//! Lints a crate can forbid, and still use `html!`. A `forbid` can't be lifted by an
//! `#[allow]` below it, one that a macro generates included, so this file compiles
//! only if `html!` doesn't need to allow them.
#![forbid(unused_imports)]

use hypersynthetic::prelude::*;

#[component]
fn Label(text: &str) -> HtmlFragment {
    html! { <span>{text}</span> }
}

#[test]
fn test_values_attributes_and_string_props_under_forbid() {
    let count = 3;
    let name = "World";
    let maybe: Option<&str> = None;
    let result = html! {
        <p class={name} hidden={false} title={maybe}>{count}" "{maybe}</p>
        <Label text="Hello" />
        <Label text="Hello {name}" />
    };

    assert_eq!(
        result.to_string(),
        r#"<p class="World">3 </p><span>Hello</span><span>Hello World</span>"#
    );
}
