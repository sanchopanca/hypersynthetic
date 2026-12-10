use hypersynthetic::{ElementData, HtmlFragment, Node, html};
extern crate alloc;

#[test]
fn test_tags_and_literal_strings() {
    let result = html! {
        <body>
            <div>
                <p>"Text"</p>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected = "<body><div><p>Text</p></div></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_tags_and_attributes() {
    let result = html! {
        <body id="main" class="container">
            <div>
                <a href="https://example.com">"Link"</a>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected = "<body id=\"main\" class=\"container\"><div><a href=\"https://example.com\">Link</a></div></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_several_children() {
    let result = html! {
        <body>
            <div>
                <p>"Text 1"</p>
                <p>"Text 2"</p>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected = "<body><div><p>Text 1</p><p>Text 2</p></div></body>";
    assert_eq!(string_representation, expected);
}
#[test]
fn test_no_children() {
    let result = html! {
        <body>
            <div>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected = "<body><div></div></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_deep_nesting() {
    let result = html! {
        <body>
            <div>
                <p><span><em>"Text"</em></span></p>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected = "<body><div><p><span><em>Text</em></span></p></div></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_one_tag_with_text() {
    let result = html! {
        <p>"Text"</p>
    };

    let string_representation = result.to_string();

    let expected = "<p>Text</p>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_self_closing() {
    let result = html! {
        <body>
            <div>
                <p>"Text 1"</p>
                <br />
                <p>"Text 2"</p>
                <br class="foo" />
                <p>"Text 3"</p>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected =
        "<body><div><p>Text 1</p><br /><p>Text 2</p><br class=\"foo\" /><p>Text 3</p></div></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_self_closing_non_void_element() {
    let result = html! {
        <div class="a" />
        <p>"Text"</p>
    };

    let expected = "<div class=\"a\"></div><p>Text</p>";
    assert_eq!(result.to_string(), expected);
}

#[test]
fn test_self_closing_void_elements() {
    let result = html! {
        <area /><base /><br /><col /><embed /><hr /><img /><input />
        <link /><meta /><source /><track /><wbr />
    };

    let expected = "<area /><base /><br /><col /><embed /><hr /><img /><input />\
                    <link /><meta /><source /><track /><wbr />";
    assert_eq!(result.to_string(), expected);
}

#[test]
fn test_self_closing_non_void_element_built_manually() {
    let mut element = ElementData::new("span".to_owned());
    element.self_closing = true;
    let fragment = HtmlFragment::new(vec![Node::Element(element)]);

    assert_eq!(fragment.to_string(), "<span></span>");
}

// Void elements are written as in HTML: they end at the `>` of their tag, with or
// without a `/` before it, and what follows is the next node, not their content.

#[test]
fn test_void_element_without_slash() {
    let result = html! {
        <p>"one"<br>"two"</p>
        <input type="text" disabled>
        <p><img src="a.png"></p>
        <hr>
    };

    assert_eq!(
        result.to_string(),
        "<p>one<br>two</p><input type=\"text\" disabled><p><img src=\"a.png\"></p><hr>"
    );
}

#[test]
fn test_void_element_is_rendered_as_written() {
    let result = html! { <br><br /><bR> };

    assert_eq!(result.to_string(), "<br><br /><bR>");
}

#[test]
fn test_void_element_without_slash_with_if_and_for() {
    let show = false;
    let result = html! {
        <p><br :for={_ in 0..2}>"a"<hr :if={show}>"b"</p>
    };

    assert_eq!(result.to_string(), "<p><br><br>ab</p>");
}

#[test]
fn test_void_element_built_manually() {
    let mut img = ElementData::new("img");
    img.set_attribute("src", "a.png");
    let fragment = HtmlFragment::new(vec![
        Node::Element(ElementData::new("br")),
        Node::Element(img),
        // Tag names aren't case-sensitive in HTML
        Node::Element(ElementData::new("HR")),
    ]);

    assert_eq!(fragment.to_string(), "<br><img src=\"a.png\"><HR>");
}

#[test]
fn test_void_element_children_are_not_rendered() {
    let mut br = ElementData::new("br");
    br.add_child(Node::text("lost"));
    assert_eq!(br.to_string(), "<br>");

    br.self_closing = true;
    assert_eq!(br.to_string(), "<br />");
}

#[test]
fn test_mixed_children() {
    let result = html! {
        <body>
            <div>
                <p>"text1"<em>"text1"</em>"text3"</p>
            </div>
        </body>
    };

    let string_representation = result.to_string();

    let expected = "<body><div><p>text1<em>text1</em>text3</p></div></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_expression() {
    let x = 41;
    let result = html! {
        <p>
            { 1 + x }
        </p>
    };

    let string_representation = result.to_string();

    let expected = "<p>42</p>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_hyphens_in_attribute_names() {
    let result = html! {
        <button hx-get="/resources">"Get 'em"</button>
    };

    let string_representation = result.to_string();

    let expected = "<button hx-get=\"/resources\">Get 'em</button>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_many_hyphens_in_attribute_names() {
    let result = html! {
        <br we-can-have-a-lot-of-hyphens="in the name" />
    };

    let string_representation = result.to_string();

    let expected = "<br we-can-have-a-lot-of-hyphens=\"in the name\" />";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_boolean_attribute() {
    let result = html! {
        <input disabled />
    };

    let string_representation = result.to_string();

    let expected = "<input disabled />";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_attributes_names_which_are_rust_keywords() {
    let result = html! {
        <input type="checkbox" checked />
    };

    let string_representation = result.to_string();

    let expected = "<input type=\"checkbox\" checked />";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_boolean_attribute_between_other_attributes() {
    let result = html! {
        <input type="text" required name="text" />
    };

    let string_representation = result.to_string();

    let expected = "<input type=\"text\" required name=\"text\" />";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_attributes_names_which_are_rust_keywords_with_hyphens() {
    let result = html! {
        <p my-type>"Text"</p>
    };

    let string_representation = result.to_string();

    let expected = "<p my-type>Text</p>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_attribute_value_substitution() {
    let x = 3;
    let result = html! {
        <p class={format!("y{x}")}>"text"</p>
    };

    let string_representation = result.to_string();

    let expected = "<p class=\"y3\">text</p>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_attribute_name_substitution() {
    let hx_method = "hx-get";
    let result = html! {
        <button {hx_method}="/resources">"Get 'em"</button>
    };

    let string_representation = result.to_string();

    let expected = "<button hx-get=\"/resources\">Get 'em</button>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_attribute_name_substitution_with_unusual_valid_names() {
    let names = ["@click", "x-on:submit.prevent", "data-ünïcode"];
    let result = html! {
        <button :for={name in names} {name}="v"></button>
    };

    let expected = "<button @click=\"v\"></button>\
                    <button x-on:submit.prevent=\"v\"></button>\
                    <button data-ünïcode=\"v\"></button>";
    assert_eq!(result.to_string(), expected);
}

#[test]
fn test_attribute_name_substitution_cannot_inject_attributes() {
    let name = "x onmouseover=alert(1) y";
    let result = html! {
        <div {name}="v" class="c"></div>
    };

    assert_eq!(result.to_string(), "<div class=\"c\"></div>");
}

// A name written twice on an element is a compile error
// (compile_fail/duplicate_attribute.rs). These aren't duplicates:

#[test]
fn test_attribute_names_that_share_a_part_are_different_attributes() {
    let result = html! {
        <div class="a" :class="b" x-bind:class="c" data-class="d"></div>
        <button x-on:click="a()" @click="b()" @click.prevent="c()"></button>
        <p data-x="1" data-y="2" data="3" x="4"></p>
    };

    let expected = concat!(
        r#"<div class="a" :class="b" x-bind:class="c" data-class="d"></div>"#,
        r#"<button x-on:click="a()" @click="b()" @click.prevent="c()"></button>"#,
        r#"<p data-x="1" data-y="2" data="3" x="4"></p>"#,
    );
    assert_eq!(result.to_string(), expected);
}

#[test]
fn test_the_same_attribute_on_different_elements() {
    let result = html! {
        <div class="a"><p class="b"></p></div><p class="c"></p>
    };

    assert_eq!(
        result.to_string(),
        r#"<div class="a"><p class="b"></p></div><p class="c"></p>"#
    );
}

#[test]
fn test_attribute_names_known_at_runtime_can_repeat() {
    // `html!` can't compare what it can't see, so these are rendered as given
    let name = "title";
    let result = html! {
        <div title="a" {name}="b" {name}="c"></div>
    };

    assert_eq!(
        result.to_string(),
        r#"<div title="a" title="b" title="c"></div>"#
    );
}

#[test]
fn test_attribute_name_substitution_cannot_break_out_of_tag() {
    let names = [
        "x><script>alert(1)</script",
        "x\"",
        "x'",
        "x/",
        "x=",
        "x\ty",
        "x\0",
        "",
    ];
    let result = html! {
        <div :for={name in names} {name}="v" class="c"></div>
    };

    assert_eq!(
        result.to_string(),
        "<div class=\"c\"></div>".repeat(names.len())
    );
}

#[test]
fn test_set_attribute_with_invalid_name_is_not_rendered() {
    let mut element = ElementData::new("div".to_owned());
    element.set_attribute("x onclick".to_owned(), "alert(1)".to_owned());

    assert_eq!(element.to_string(), "<div></div>");
}

#[test]
fn test_several_elements_without_a_parent() {
    let result = html! {
        <head></head>
        <body></body>
    };

    let string_representation = result.to_string();

    let expected = "<head></head><body></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_doctype() {
    let result = html! {
        <!doctype html>
        <head></head>
        <body></body>
    };

    let string_representation = result.to_string();

    let expected = "<!DOCTYPE html><head></head><body></body>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_escaping_in_expression() {
    let result = html! {
        <div>
            <p>{ "<script>alert(1)</script>" }</p>
        </div>
    };

    let string_representation = result.to_string();

    let expected = "<div><p>&lt;script&gt;alert(1)&lt;/script&gt;</p></div>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_escaping_in_literal() {
    let result = html! {
        <div>
            <p>"<script>alert(1)</script>"</p>
        </div>
    };

    let string_representation = result.to_string();

    let expected = "<div><p>&lt;script&gt;alert(1)&lt;/script&gt;</p></div>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_escaping_in_attribute_value_literal() {
    let result = html! {
        <div class="<script>alert(1)</script>"></div>
    };

    let string_representation = result.to_string();

    let expected = "<div class=\"&lt;script&gt;alert(1)&lt;/script&gt;\"></div>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_quote_scaping_in_attribute_value() {
    let value = "\"";
    let result = html! {
        <input value="{value}" />
    };

    let string_representation = result.to_string();

    let expected = "<input value=\"&quot;\" />";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_escaping_in_attribute_value_expression() {
    let result = html! {
        <div class={ "<script>alert(1)</script>" }></div>
    };

    let string_representation = result.to_string();

    let expected = "<div class=\"&lt;script&gt;alert(1)&lt;/script&gt;\"></div>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_invalid_attribute_name_is_not_rendered() {
    let result = html! {
        <div { "<script>alert(1)</script>" }="whatever"></div>
    };

    let string_representation = result.to_string();

    let expected = "<div></div>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_interpolation_in_attr_values() {
    struct S {
        a: &'static str,
        b: i32,
    }

    let s = S { a: "est", b: 42 };
    let result = html! {
        <div id="t{s.a}-{s.b}{s.a}">"Text"</div>
    };

    let string_representation = result.to_string();

    let expected = "<div id=\"test-42est\">Text</div>";
    assert_eq!(string_representation, expected);
}

#[test]
fn test_escaped_braces_in_attr_value() {
    let result = html! {
        <div x-data="{{ open: false }}" hx-vals="{{\"a\": 1}}"></div>
    };

    assert_eq!(
        result.to_string(),
        "<div x-data=\"{ open: false }\" hx-vals=\"{&quot;a&quot;: 1}\"></div>"
    );
}

#[test]
fn test_escaped_braces_and_interpolation_in_attr_value() {
    let count = 5;
    let result = html! {
        <div x-data="{{ count: {count} }}"></div>
    };

    assert_eq!(result.to_string(), "<div x-data=\"{ count: 5 }\"></div>");
}

#[test]
fn test_escaped_braces_are_consistent_between_text_and_attr_value() {
    let result = html! {
        <p title="{{x}}">"{{x}}"</p>
    };

    assert_eq!(result.to_string(), "<p title=\"{x}\">{x}</p>");
}

#[test]
fn test_colons_in_attr_names() {
    let result = html! {
        <form
            hx-on::after-request="this.reset()"
        >
        </form>
    };

    let string_representation = result.to_string();

    let expected = "<form hx-on::after-request=\"this.reset()\"></form>";
    assert_eq!(string_representation, expected);
}

#[test]
fn document_that_whitespace_after_punctuation_in_attribute_names_is_ignored() {
    // Whitespace before punctuation ends the name: see test_attribute_boundaries.rs
    let result = html! {
        <div data- test = "1"></div>
    };

    let string_representation = result.to_string();

    let expected = "<div data-test=\"1\"></div>";

    assert_eq!(string_representation, expected);
}

#[test]
fn test_disable_html_escaping() {
    let i_know_what_i_am_doing = "<span>I know what I am doing</span>";

    let result = html! {
        <div>{{i_know_what_i_am_doing}}</div>
    };

    let string_representation = result.to_string();

    let expected = "<div><span>I know what I am doing</span></div>";

    assert_eq!(string_representation, expected);
}

// Only the first character has to be an ASCII letter
#[test]
fn test_unusual_element_names() {
    let result = html! {
        <a_b>"1"</a_b><x1>"2"</x1><café>"3"</café><my-_x>"4"</my-_x>
    };

    assert_eq!(
        result.to_string(),
        "<a_b>1</a_b><x1>2</x1><café>3</café><my-_x>4</my-_x>"
    );
}

// HTML finds an element's closing tag ignoring the ASCII case of the name, in SVG
// too. The element has one name: the one in its opening tag.
#[test]
fn test_closing_tag_ignores_the_case_of_the_name() {
    let result = html! {
        <div>"a"</dIV>
        <dIV>"b"</div>
        <svg><foreignObject>"c"</foreignobject><lineargradient></linearGradient></svg>
        <my-Widget>"d"</my-widget>
    };

    assert_eq!(
        result.to_string(),
        "<div>a</div><dIV>b</dIV>\
         <svg><foreignObject>c</foreignObject><lineargradient></lineargradient></svg>\
         <my-Widget>d</my-Widget>"
    );
}

// An uppercase first letter makes a name a component's, but a component's name is a
// Rust path, which can't have a hyphen: a name with one is a custom element's, whatever
// its case, as in HTML
#[test]
fn test_hyphenated_name_with_an_uppercase_first_letter_is_an_element() {
    let result = html! {
        <my-widget>"a"</My-widget>
        <My-Widget class="b">"b"</my-widget>
        <X-y />
    };

    assert_eq!(
        result.to_string(),
        r#"<my-widget>a</my-widget><My-Widget class="b">b</My-Widget><X-y></X-y>"#
    );
}

#[test]
fn test_closing_tag_ignores_case_with_children_and_directives() {
    let show = true;
    let result = html! {
        <ul>
            <li :for={n in 1..=2}><b :if={show}>{n}</b></lI>
        </uL>
        <script>"if (a < b) {{ go(); }}"</sCRIPT>
    };

    assert_eq!(
        result.to_string(),
        "<ul><li><b>1</b></li><li><b>2</b></li></ul><script>if (a < b) { go(); }</script>"
    );
}

#[test]
fn test_custom_elements() {
    let result = html! {
        <my-widget some-attr="x">
            <x-child-element />
            <sl-button-group :for={i in 0..2}>{i}</sl-button-group>
        </my-widget>
    };

    assert_eq!(
        result.to_string(),
        "<my-widget some-attr=\"x\"><x-child-element></x-child-element>\
         <sl-button-group>0</sl-button-group><sl-button-group>1</sl-button-group></my-widget>"
    );
}

// A part after a hyphen can start with a digit: to Rust it's a number, not a word
#[test]
fn test_custom_elements_with_digits() {
    let result = html! {
        <x-1>
            <my-1st-widget />
            <x-1_0></x-1_0>
            <x-2d />
        </x-1>
    };

    assert_eq!(
        result.to_string(),
        "<x-1><my-1st-widget></my-1st-widget><x-1_0></x-1_0><x-2d></x-2d></x-1>"
    );
}

#[test]
fn test_keyword_tag_names() {
    let result = html! {
        <svg>
            <use href="#icon" />
            <use href="#other"></use>
        </svg>
        <x-type></x-type>
    };

    assert_eq!(
        result.to_string(),
        "<svg><use href=\"#icon\"></use><use href=\"#other\"></use></svg><x-type></x-type>"
    );
}

#[test]
fn test_alpine_attribute_names() {
    let result = html! {
        <form
            @click="open = !open"
            @click.outside="open = false"
            x-on:submit.prevent="save()"
            x-on:input.debounce.500ms="search()"
            :class="{{ active: open }}"
            data-2="two"
        ></form>
    };

    assert_eq!(
        result.to_string(),
        "<form \
         @click=\"open = !open\" \
         @click.outside=\"open = false\" \
         x-on:submit.prevent=\"save()\" \
         x-on:input.debounce.500ms=\"search()\" \
         :class=\"{ active: open }\" \
         data-2=\"two\"\
         ></form>"
    );
}

#[test]
fn test_literal_text_escaping() {
    let result = html! {
        <p>"Tom & Jerry <3 \"double\" 'single' {{braces}} ünïcødé &amp;"</p>
    };
    assert_eq!(
        result.to_string(),
        "<p>Tom &amp; Jerry &lt;3 \"double\" 'single' {braces} ünïcødé &amp;amp;</p>"
    );
}
