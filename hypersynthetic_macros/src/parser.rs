use proc_macro2::{Group, Span, TokenStream as TokenStream2, TokenTree};
use syn::{
    Expr, Ident, LitFloat, LitInt, LitStr, Pat, Path, Result, Token, braced,
    ext::IdentExt,
    parse::{Parse, ParseStream},
    token::Brace,
};

use crate::{
    attributes::{
        AttrName, AttrValue, Attribute, ForExpr, InterpolatedSegment, InterpolatedString,
        LiteralName, RegularAttribute,
    },
    nodes::{Component, Node, NodeCollection, Tag, TagName},
    utils::{extract_ident_from_path, is_path_pascal_case, path_to_string},
};

impl Parse for Node {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![<]) && input.peek2(Token![!]) {
            let _: Token![<] = input.parse()?;
            let _: Token![!] = input.parse()?;
            expect_word(input, "DOCTYPE")?;
            expect_word(input, "html")?;
            input
                .parse::<Token![>]>()
                .map_err(|err| syn::Error::new(err.span(), DOCTYPE_ERROR))?;
            return Ok(Node::DocType);
        }

        // A closing tag where a node should start. Only at the top level: inside an
        // element, the check for its closing tag below gets there first.
        if input.peek(Token![<]) && input.peek2(Token![/]) {
            let _: Token![<] = input.parse()?;
            let slash: Token![/] = input.parse()?;
            let name = TagName::parse_after(input, slash.span)?;
            // `</BR>` too: a component's name, but with nothing open it can only
            // have been meant for a `<br>`
            if let Some(written) = void_element_name(&name) {
                return Err(name.error(void_closing_tag(&written)));
            }
            return Err(name.error(format!(
                "unexpected closing tag `</{name}>`: no `<{name}>` is open here"
            )));
        }

        if input.peek(Token![<]) {
            let opening: Token![<] = input.parse()?;
            let tag_name = TagName::parse_after(input, opening.span)?;

            let mut attributes = Vec::new();

            let mut end_of_regular_tag = input.peek(Token![>]);
            let mut end_of_self_closing_tag = input.peek(Token![/]) && input.peek2(Token![>]);
            let mut end_of_tag = end_of_regular_tag || end_of_self_closing_tag;

            // Parse attributes until end of tag
            let mut seen_if = false;
            let mut seen_for = false;
            while !end_of_tag {
                let attribute_span = input.span();
                let attribute = Attribute::parse_in_tag(input, opening.span)?;
                match attribute {
                    Attribute::If(_) if seen_if => {
                        return Err(syn::Error::new(
                            attribute_span,
                            "duplicate `:if`; combine the conditions with `&&`",
                        ));
                    }
                    Attribute::For(_) if seen_for => {
                        return Err(syn::Error::new(
                            attribute_span,
                            "duplicate `:for`; wrap the element in another one to nest loops",
                        ));
                    }
                    Attribute::If(_) => seen_if = true,
                    Attribute::For(_) => seen_for = true,
                    Attribute::RegularAttribute(_) => {}
                }
                attributes.push(attribute);

                end_of_regular_tag = input.peek(Token![>]);
                end_of_self_closing_tag = input.peek(Token![/]) && input.peek2(Token![>]);
                end_of_tag = end_of_regular_tag || end_of_self_closing_tag;
            }

            match tag_name {
                TagName::Component(_) => {
                    validate_prop_names(&attributes)?;
                    reject_duplicate_props(&attributes)?;
                }
                TagName::Element(_) => reject_duplicate_attributes(&attributes)?,
            }

            if end_of_self_closing_tag {
                let _: Token![/] = input.parse()?;
            }
            let _: Token![>] = input.parse()?;

            // A self-closing tag (`<Card />`, `<br />`) and a void element as HTML
            // writes it (`<br>`) end here: no children, no closing tag. What follows
            // is the next node.
            let is_void =
                matches!(&tag_name, TagName::Element(name) if is_void_element(&name.value()));
            if end_of_self_closing_tag || is_void {
                return Ok(match tag_name {
                    TagName::Component(name) => Node::Component(Component {
                        name,
                        props: attributes,
                        children: Vec::new(),
                    }),
                    TagName::Element(name) => Node::Element(Tag {
                        name,
                        attributes,
                        children: Vec::new(),
                        self_closing: end_of_self_closing_tag,
                    }),
                });
            }

            // A tag name starts with an identifier or, for a component with an
            // absolute path (`<::ui::Card>`), with `::`: what `TagName::parse` accepts
            let mut children: Vec<Node> = Vec::new();
            while input.peek(Token![<]) && (input.peek2(Ident::peek_any) || input.peek2(Token![::]))
                || input.peek(LitStr)
                || input.peek(Brace)
            {
                let child: Node = input.parse()?;
                children.push(child);
            }

            // Check for the closing tag
            if input.peek(Token![<])
                && input.peek2(Token![/])
                && (input.peek3(Ident::peek_any) || input.peek3(Token![::]))
            {
                let _: Token![<] = input.parse()?;
                let slash: Token![/] = input.parse()?;
                let closing_tag_name = TagName::parse_after(input, slash.span)?;
                reject_void_closing_tag(&closing_tag_name)?;
                if !tag_name.is_closed_by(&closing_tag_name) {
                    Err(closing_tag_name
                        .error(mismatched_closing_tag(&tag_name, &closing_tag_name)))
                } else {
                    let _: Token![>] = input.parse()?;

                    if matches!(tag_name, TagName::Component(_)) && !children.is_empty() {
                        reject_children_attribute(&attributes)?;
                    }

                    Ok(match tag_name {
                        TagName::Component(name) => Node::Component(Component {
                            name,
                            props: attributes,
                            children,
                        }),
                        TagName::Element(name) => Node::Element(Tag {
                            children: match raw_text_language(&name.value()) {
                                Some(language) => {
                                    raw_text_children(&name.value(), language, children)?
                                }
                                None => children,
                            },
                            name,
                            attributes,
                            self_closing: false,
                        }),
                    })
                }
            } else if input.is_empty() {
                Err(tag_name.error(format!(
                    "unclosed `<{tag_name}>`{}",
                    void_component_note(&tag_name)
                )))
            } else {
                Err(input.error(format!(
                    "expected a string, `{{expression}}`, a tag, or `</{tag_name}>`"
                )))
            }
        } else if input.peek(LitStr) {
            Ok(Node::Text(input.parse()?))
        } else if input.peek(Brace) {
            let content_brackets;
            braced!(content_brackets in input);

            // Peek ahead to see if there's another pair of braces
            if content_brackets.peek(Brace) {
                // If there's another pair of braces, parse the inner content
                let inner_brackets;
                braced!(inner_brackets in content_brackets);
                let content_expr: Expr = inner_brackets.parse()?;
                Ok(Node::UnescapedExpression(content_expr))
            } else {
                // If there's only one pair of braces, parse the content normally
                let content_expr: Expr = content_brackets.parse()?;
                Ok(Node::Expression(content_expr))
            }
        } else {
            Err(input.error("Expected a node"))
        }
    }
}

const DOCTYPE_ERROR: &str = "expected `<!DOCTYPE html>`";

/// Parses `word` (case-insensitively), as part of `<!DOCTYPE html>`.
fn expect_word(input: ParseStream, word: &str) -> Result<()> {
    let ident = input
        .call(Ident::parse_any)
        .map_err(|err| syn::Error::new(err.span(), DOCTYPE_ERROR))?;
    if ident.to_string().eq_ignore_ascii_case(word) {
        Ok(())
    } else {
        Err(syn::Error::new(ident.span(), DOCTYPE_ERROR))
    }
}

impl TagName {
    /// Parses the name of a tag, after its `<` or `</`: `opening` is the span of the
    /// `<` or `/` just before the name.
    ///
    /// Whitespace ends a name, and tokens carry none, so their positions tell where it
    /// is. They can be trusted only where the name was written in one place: a name
    /// put together by `macro_rules!` (`<$name-icon>`) has parts from the macro and
    /// parts from its call, whose positions say nothing about each other. Such a name
    /// can still start right after its `<`, but the two won't touch: the `<` comes
    /// from the macro, and `$name` from somewhere else.
    fn parse_after(input: ParseStream, opening: Span) -> Result<Self> {
        let positions_tell = whitespace_between(opening, input.span()) == Some(false);
        // Whether there's whitespace between `before` and the next token, `None` when
        // it can't be told
        let gap_after = |before: Span| {
            positions_tell
                .then(|| whitespace_between(before, input.span()))
                .flatten()
        };

        let start = input.span();
        // Element names can be Rust keywords (SVG's `<use>`), which a path can't
        // be, unless it's a path keyword followed by `::` (`crate::Card`)
        let is_path = input.peek(Ident) || input.peek(Token![::]) || input.peek2(Token![::]);
        let first_part = if is_path {
            let mut path: Path = input.parse()?;
            // A path can't have a hyphen, so `My-widget` can't be a component's name,
            // whatever its first letter: it's a custom element's, as in HTML. The
            // hyphens are read below, with the element names' rules. `<My -x>` is
            // `My` and an attribute, as `<x -b>` is
            let last = extract_ident_from_path(&path).span();
            let hyphen_follows = input.peek(Token![-]) && gap_after(last) != Some(true);
            if is_path_pascal_case(&path) && !hyphen_follows {
                add_path_separators(&mut path);
                return Ok(TagName::Component(path));
            }
            // Only components can be paths: `<foo::bar>` isn't an element
            match path.get_ident() {
                Some(ident) => ident.clone(),
                None => {
                    // The rest of the name too, so that the error shows all of it:
                    // `ui::My-widget`, not `ui::My` or `-widget`
                    let path_name = path_to_string(&path);
                    let mut name = path_name.clone();
                    let end = read_rest_of_name(input, &mut name, last, gap_after)?;
                    let reason = if hyphen_follows {
                        "component names can't have a hyphen"
                    } else {
                        "component names start with an uppercase letter"
                    };
                    let message = format!(
                        "`{name}` isn't a valid tag name: element names can't be paths, \
                         and {reason}"
                    );
                    return Err(if name == path_name {
                        syn::Error::new_spanned(&path, message)
                    } else {
                        LiteralName::new(&name, start, end).error(message)
                    });
                }
            }
        } else {
            input.call(Ident::parse_any)?
        };
        let mut name = first_part.to_string();
        let end = read_rest_of_name(input, &mut name, first_part.span(), gap_after)?;
        let name = LiteralName::new(&name, first_part.span(), end);

        // An HTML tag name starts with an ASCII letter: a browser shows `<_foo>` as
        // text. It's the one rule for tag names that a name made of identifiers and
        // `-` can break. The renderer checks all of them, for names that only exist
        // at runtime: `is_valid_tag_name` in `hypersynthetic/src/lib.rs`, which skips
        // the element. A name refused there has to be refused here.
        if !name.value().starts_with(|c: char| c.is_ascii_alphabetic()) {
            return Err(name.error(format!(
                "`{}` isn't a valid tag name: element names start with an ASCII \
                 letter (`a` to `z`), and component names with an uppercase letter",
                name.value()
            )));
        }
        Ok(TagName::Element(name))
    }
}

/// Reads the rest of a tag name after its first part, which ends at `end`, onto
/// `name`, and returns where the name ends now. `gap_after` says whether there's
/// whitespace between a token and the next, `None` where it can't be told (see
/// `TagName::parse_after`).
///
/// Custom elements have hyphens in their names, and can have dots: `<my-widget>`,
/// `<x-a.b>`. Whitespace before punctuation ends a name, as in HTML: `<x -b>` is the
/// element `x` and the attribute `-b`, `<x-a .b>` the element `x-a` and the attribute
/// `.b`.
///
/// A part can start with a digit, which makes it a number to Rust: `1`, `1st` (a
/// suffix), `1_0`, `1e3`, `1.5`. Its text as written is the name's, and only has
/// characters HTML allows in one.
///
/// Whitespace *after* punctuation isn't looked for, so `<x- a>` is `x-a`, where HTML
/// has `x-` and an attribute. The same as attribute names, and for the same reason: in
/// `<icon-$name>` from `macro_rules!`, the `<` and `icon` touch, but `$name` is written
/// at the call, so the positions show a gap that isn't there. Where they can't tell, a
/// hyphen still joins, as it did before positions were asked, and a dot doesn't.
fn read_rest_of_name(
    input: ParseStream,
    name: &mut String,
    mut end: Span,
    gap_after: impl Fn(Span) -> Option<bool>,
) -> Result<Span> {
    let mut after_punctuation = false;
    loop {
        let (part, span) = if input.peek(Token![-]) || input.peek(Token![.]) {
            let gap = if after_punctuation {
                Some(false)
            } else {
                gap_after(end)
            };
            let joins = gap == Some(false) || (gap.is_none() && input.peek(Token![-]));
            if !joins {
                break;
            }
            if input.peek(Token![-]) {
                let hyphen: Token![-] = input.parse()?;
                ("-".to_owned(), hyphen.span)
            } else {
                let dot: Token![.] = input.parse()?;
                (".".to_owned(), dot.span)
            }
        // A word or a number only after punctuation: two of them in a row can't
        // touch, they'd be one token
        } else if after_punctuation && input.peek(LitInt) {
            let number: LitInt = input.parse()?;
            (number.to_string(), number.span())
        } else if after_punctuation && input.peek(LitFloat) {
            let number: LitFloat = input.parse()?;
            (number.to_string(), number.span())
        } else if after_punctuation && input.peek(Ident::peek_any) {
            let word = input.call(Ident::parse_any)?;
            (word.to_string(), word.span())
        } else {
            break;
        };
        after_punctuation = part == "-" || part == ".";
        name.push_str(&part);
        end = span;
    }
    Ok(end)
}

/// Writes a component's type arguments the way an expression needs them:
/// `Shows<u64>` becomes `Shows::<u64>`.
///
/// A tag can have them either way. `Path`'s parser reads a path as it's written in a
/// type, where both are allowed, but `html!` writes the path into an expression,
/// where `Shows < u64 > ...` is two comparisons: the `::` is what tells them apart
/// there. In a tag nothing else can follow the name and start with `<`, so there's
/// nothing to tell apart, and the `::` doesn't have to be asked for.
///
/// Done here, so that there's one form from here on: a closing tag matches whichever
/// way each of the two is written, and errors show the name with `::`.
fn add_path_separators(path: &mut Path) {
    for segment in &mut path.segments {
        if let syn::PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
            // The new token is where the `<` is: there's no token of its own to point at
            arguments
                .colon2_token
                .get_or_insert_with(|| Token![::](arguments.lt_token.span));
        }
    }
}

/// Elements that can't have content: they end with their tag, `<br>` or `<br />`.
/// See <https://html.spec.whatwg.org/multipage/syntax.html#void-elements>.
///
/// This list is a copy. The renderer has the same one, to leave out the closing tag:
/// `is_void_element` in `hypersynthetic/src/lib.rs`. A proc-macro crate and the crate
/// that uses it can't share a function, so a change here has to be made there too.
fn is_void_element(tag_name: &str) -> bool {
    const VOID_ELEMENTS: [&str; 13] = [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source",
        "track", "wbr",
    ];
    VOID_ELEMENTS
        .iter()
        .any(|void| void.eq_ignore_ascii_case(tag_name))
}

/// The error for a closing tag that doesn't end the tag that is open.
fn mismatched_closing_tag(open: &TagName, closing: &TagName) -> String {
    // `</DIV>` closes `<div>` in HTML. Here its first letter makes it a component
    // name, which never closes an element: without a word about that, "expected
    // `div`, found `DIV`" would look like a bug next to `</dIV>`, which is accepted
    if let (TagName::Element(name), TagName::Component(_)) = (open, closing) {
        let name = name.value();
        let closing = closing.to_string();
        if closing.eq_ignore_ascii_case(&name) {
            return format!(
                "`</{closing}>` doesn't close `<{name}>`: `{closing}` starts with an \
                 uppercase letter, which makes it a component name. Write `</{name}>`"
            );
        }
    }
    // `</BR>` is a component's closing tag too, but where it closes nothing, it was
    // meant for a `<br>`, and gets what `</br>` gets. Unless it was meant for the
    // tag that is open: `<Br>` is a component's name like any other
    if let TagName::Component(path) = closing
        && let Some(ident) = path.get_ident()
    {
        let closing = ident.to_string();
        if is_void_element(&closing) && !open.to_string().eq_ignore_ascii_case(&closing) {
            return void_closing_tag(&closing);
        }
    }
    // `<Br>"x"</BR>` was meant to close the component: the note about the void
    // element is for a `<BR>` that wasn't closed at all
    let note = if closing.to_string().eq_ignore_ascii_case(&open.to_string()) {
        String::new()
    } else {
        void_component_note(open)
    };
    format!("expected closing tag `{open}`, found `{closing}`{note}")
}

/// `</br>` closes nothing: a void element ended with its own tag. It's an error in
/// HTML too, which browsers recover from quietly: they ignore `</input>`, and read
/// `</br>` as one more `<br>`.
fn reject_void_closing_tag(tag_name: &TagName) -> Result<()> {
    match tag_name {
        TagName::Element(name) if is_void_element(&name.value()) => {
            Err(tag_name.error(void_closing_tag(&name.value())))
        }
        _ => Ok(()),
    }
}

/// The error for `</closing>`, written where nothing is open but the void element
/// `<element>`, which has no closing tag.
fn void_closing_tag(closing: &str) -> String {
    format!(
        "`<{}>` is a void element, so it has no closing tag: remove `</{closing}>`",
        closing.to_ascii_lowercase()
    )
}

/// The tag's name as written, if it's a void element's in any case: `br`, `bR`, and
/// `BR`, which is a component's name.
fn void_element_name(tag_name: &TagName) -> Option<String> {
    let name = match tag_name {
        TagName::Element(name) => name.value(),
        TagName::Component(path) => path.get_ident()?.to_string(),
    };
    is_void_element(&name).then_some(name)
}

/// For an error about a tag that isn't closed: if it's a component named like a void
/// element (`<BR>`), it was probably meant to be the element, which needs no closing
/// tag. A component named `BR` can exist, so it's only a note on the error.
fn void_component_note(open: &TagName) -> String {
    match (open, void_element_name(open)) {
        (TagName::Component(_), Some(name)) => format!(
            ". `{name}` starts with an uppercase letter, which makes it a component, and a \
             component needs a closing tag. For the void element, write `<{}>`",
            name.to_ascii_lowercase()
        ),
        _ => String::new(),
    }
}

/// The language of an element whose content is JavaScript or CSS, not HTML: browsers
/// don't decode entities there, so HTML escaping would change the code.
/// See <https://html.spec.whatwg.org/multipage/syntax.html#raw-text-elements>.
///
/// Tag names ignore case in HTML: `<sCRIPT>` is a script. The renderer asks the same
/// question, to keep the content from closing the element: `RawText::of` in
/// `hypersynthetic/src/lib.rs`. The two have to give the same answer for every name,
/// so a change here has to be made there too.
fn raw_text_language(tag_name: &str) -> Option<&'static str> {
    if tag_name.eq_ignore_ascii_case("script") {
        Some("JavaScript")
    } else if tag_name.eq_ignore_ascii_case("style") {
        Some("CSS")
    } else {
        None
    }
}

/// String literals in a raw text element are code, written by the template's author,
/// so they become raw text. Values would need JavaScript or CSS escaping, which
/// `{expression}` can't do, so they must be inserted unescaped with `{{expression}}`.
fn raw_text_children(tag_name: &str, language: &str, children: Vec<Node>) -> Result<Vec<Node>> {
    // The renderer makes sure the content can't close the element, but a value is
    // still inserted as code
    let advice = format!(
        "insert the value unescaped with `{{{{...}}}}`, and make sure it's safe as {language}"
    );
    children
        .into_iter()
        .map(|child| match child {
            Node::Text(text) => match text.literal() {
                Some(raw) => Ok(Node::RawText(raw)),
                None => Err(syn::Error::new(
                    text.lit.span(),
                    format!(
                        "`<{tag_name}>` content isn't HTML, so `{{...}}` in a string \
                         can't escape values for it: close the string and {advice}"
                    ),
                )),
            },
            Node::Expression(expr) => Err(syn::Error::new_spanned(
                expr,
                format!(
                    "`<{tag_name}>` content isn't HTML, so `{{...}}` can't escape values for it: {advice}"
                ),
            )),
            // A browser reads everything up to the closing tag as code, so tags in
            // it would be JavaScript or CSS syntax errors
            Node::Element(element) => Err(element.name.error(format!(
                "`<{tag_name}>` content isn't HTML, so it can't contain elements: \
                 write the code as a string literal"
            ))),
            Node::Component(component) => Err(syn::Error::new_spanned(
                &component.name,
                format!(
                    "`<{tag_name}>` content isn't HTML, so it can't contain components, \
                     which render HTML: write the code as a string literal"
                ),
            )),
            other => Ok(other),
        })
        .collect()
}

/// An element can have an attribute once. A second one with the same name is an
/// error in HTML, which browsers recover from quietly: they use the first and ignore
/// the rest, so in `<div class="a" class="b">` the class is `a`. See
/// <https://html.spec.whatwg.org/multipage/parsing.html#parse-error-duplicate-attribute>.
///
/// Names are compared ignoring ASCII case, since an HTML parser lowercases them
/// before it compares them, in SVG too: `ID` and `id` are one attribute.
///
/// Only names written in the template are checked. A `{name}="…"` isn't known until
/// the program runs, and may still repeat another one.
///
/// Components have their own rule: see [reject_duplicate_props].
fn reject_duplicate_attributes(attributes: &[Attribute]) -> Result<()> {
    let Some((first, name)) = find_repeated_name(attributes, str::eq_ignore_ascii_case) else {
        return Ok(());
    };
    let name_str = name.value();
    let same_as = if first == name_str {
        String::new()
    } else {
        format!("it's `{first}` again, since attribute names ignore case in HTML, and ")
    };
    Err(name.error(format!(
        "duplicate attribute `{name_str}`: {same_as}browsers use the first one and \
             ignore the rest"
    )))
}

/// A component takes each prop once. The props builder refuses a second one too, but
/// the only way it has is a type error: "expected
/// `CardPropsBuilder_Error_Repeated_field_title`, found `&str`", at the prop's value.
///
/// Names are compared exactly: props are Rust identifiers, so `Title` and `title` are
/// two props. And nothing is missed here, unlike for an element: a component has no
/// `{name}="…"`, so every prop it gets has its name written in the tag.
fn reject_duplicate_props(props: &[Attribute]) -> Result<()> {
    match find_repeated_name(props, |first, name| first == name) {
        Some((_, name)) => Err(name.error(format!(
            "prop `{}` is given twice: a prop takes one value, so remove one of them",
            name.value()
        ))),
        None => Ok(()),
    }
}

/// The first name in `attributes` that was written before, for what `is_same` calls
/// the same name: the earlier name, and the one that repeats it. Names that aren't
/// written in the template (`{name}="…"`) and `:if`/`:for` are skipped.
fn find_repeated_name(
    attributes: &[Attribute],
    is_same: impl Fn(&str, &str) -> bool,
) -> Option<(String, &LiteralName)> {
    let mut seen: Vec<String> = Vec::new();
    for attribute in attributes {
        let Attribute::RegularAttribute(RegularAttribute {
            name: AttrName::Literal(name),
            ..
        }) = attribute
        else {
            continue;
        };
        let name_str = name.value();
        if let Some(first) = seen.iter().find(|first| is_same(first, &name_str)) {
            return Some((first.clone(), name));
        }
        seen.push(name_str);
    }
    None
}

/// Props become builder method calls (`.data_id(…)`), so their names must be
/// Rust identifiers, unlike HTML attribute names which can contain `-`, `:`, `@`
/// and `.`.
fn validate_prop_names(props: &[Attribute]) -> Result<()> {
    for prop in props {
        let Attribute::RegularAttribute(RegularAttribute { name, .. }) = prop else {
            continue;
        };
        match name {
            AttrName::Expression(expr) => {
                return Err(syn::Error::new_spanned(
                    expr,
                    "component prop names can't be expressions, write the prop name literally",
                ));
            }
            AttrName::Literal(name) => {
                let name_str = name.value();
                // Attribute names can be numbers (`data-2`, and so `2` on its own),
                // identifiers can't: making one from `5` would panic. Checked first,
                // so that `2-x` doesn't get the suggestion `2_x`.
                if name_str.starts_with(|c: char| c.is_ascii_digit()) {
                    return Err(name.error(format!(
                            "invalid prop name `{name_str}`: component props are Rust identifiers, which can't start with a digit"
                        ),
                    ));
                }
                // The name without the `r#` of a raw identifier, if it has one. The
                // parameter may be written `r#type`, which invites writing the prop
                // that way too: the errors below are about the name that was meant.
                let plain = name_str.strip_prefix("r#").unwrap_or(&name_str);
                let is_word = |c: char| c.is_alphanumeric() || c == '_';

                // Keywords are fine: the setter is called as `r#type`. These are the
                // ones that can't be raw identifiers, so they can't name a parameter:
                // https://doc.rust-lang.org/reference/identifiers.html#raw-identifiers
                if matches!(plain, "self" | "Self" | "super" | "crate" | "_") {
                    return Err(name.error(format!(
                            "invalid prop name `{name_str}`: it can't be a parameter name, so no component has this prop"
                        ),
                    ));
                }
                // `r#type` is a Rust identifier, so the message below would be wrong
                // about it, and its suggestion (`r_type`) about the prop
                if plain != name_str && plain.chars().all(is_word) {
                    return Err(name.error(format!(
                            "invalid prop name `{name_str}`: write `{plain}`. The `r#` is only for Rust code, and `html!` doesn't need it"
                        ),
                    ));
                }
                if !name_str.chars().all(is_word) {
                    // A `#` only gets into a name with a raw identifier (`data-r#type`):
                    // it stays in its word, which then loses the `r#` as a whole
                    let words: Vec<&str> = name_str
                        .split(|c| !is_word(c) && c != '#')
                        .map(|word| word.strip_prefix("r#").unwrap_or(word))
                        .filter(|word| !word.is_empty())
                        .collect();
                    let suggestion = words.join("_");
                    return Err(name.error(format!(
                            "invalid prop name `{name_str}`: component props are Rust identifiers, try `{suggestion}`"
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The content between a component's tags is passed as its `children` prop,
/// so it can't also be given as an attribute.
fn reject_children_attribute(props: &[Attribute]) -> Result<()> {
    let children_attribute = props.iter().find_map(|prop| match prop {
        Attribute::RegularAttribute(RegularAttribute {
            name: AttrName::Literal(name),
            ..
        }) if name.value() == "children" => Some(name),
        _ => None,
    });
    match children_attribute {
        Some(name) => Err(name.error(
            "`children` is given twice: as an attribute and as the content between the tags",
        )),
        None => Ok(()),
    }
}

impl Attribute {
    /// Parses an attribute of the tag whose `<` is at `opening`.
    fn parse_in_tag(input: ParseStream, opening: Span) -> Result<Self> {
        if input.peek(Token![:]) {
            if input.peek2(Token![for]) {
                let _: Token![:] = input.parse()?;
                let _: Token![for] = input.parse()?;
                let _: Token![=] = input.parse()?;

                let content;
                braced!(content in input);
                return Ok(Attribute::For(Box::new(content.parse()?)));
            } else if input.peek2(Token![if]) {
                let _: Token![:] = input.parse()?;
                let _: Token![if] = input.parse()?;
                let _: Token![=] = input.parse()?;

                let content;
                braced!(content in input);
                return Ok(Attribute::If(content.parse()?));
            }
        }
        let name = AttrName::parse_in_tag(input, opening)?;

        // If the next token is '=', then expect a value. Otherwise, no value.
        let value = if input.peek(Token![=]) {
            let _: Token![=] = input.parse()?;
            Some(input.parse()?)
        } else {
            None
        };

        Ok(Attribute::RegularAttribute(RegularAttribute {
            name,
            value,
        }))
    }
}

impl AttrName {
    /// Parses an attribute's name, in the tag whose `<` is at `opening`.
    fn parse_in_tag(input: ParseStream, opening: Span) -> Result<Self> {
        if input.peek(Brace) {
            let content_brackets;
            braced!(content_brackets in input);
            let content_expr: Expr = content_brackets.parse()?;
            return Ok(AttrName::Expression(Box::new(content_expr)));
        }

        let start = input.span();
        // The last token that went into the name
        let mut end = start;

        let mut name = String::new();
        // The last token, if it was a word: a second word starts another attribute,
        // and so does punctuation that doesn't touch the word (see `starts_new_attribute`)
        let mut word: Option<Span> = None;
        loop {
            if word.is_some_and(|word| starts_new_attribute(input, word, opening)) {
                break;
            }
            let next = input.span();
            let lookahead = input.lookahead1();
            // Any identifier, including Rust keywords (`type`, `for`, `async`) and
            // `true`/`false`, which are all identifiers at the token level
            if lookahead.peek(Ident::peek_any) {
                if word.is_some() {
                    break;
                }
                let ident = input.call(Ident::parse_any)?;
                name.push_str(&ident.to_string());
                word = Some(ident.span());
            } else if lookahead.peek(Token![-]) {
                let _: Token![-] = input.parse()?;
                name.push('-');
                word = None;
            } else if lookahead.peek(Token![:]) {
                let _: Token![:] = input.parse()?;
                name.push(':');
                word = None;
            // Alpine.js: `@click`, `x-on:submit.prevent`
            } else if lookahead.peek(Token![@]) {
                let _: Token![@] = input.parse()?;
                name.push('@');
                word = None;
            } else if lookahead.peek(Token![.]) {
                let _: Token![.] = input.parse()?;
                name.push('.');
                word = None;
            // Numbers, with suffixes: `data-2`, `.debounce.500ms`
            } else if lookahead.peek(LitInt) {
                if word.is_some() {
                    break;
                }
                let token: LitInt = input.parse()?;
                name.push_str(&token.to_string());
                word = Some(token.span());
            } else {
                break;
            }
            // Every branch that didn't leave the loop took one token: the one at `next`
            end = next;
        }

        if !name.is_empty() {
            Ok(AttrName::Literal(LiteralName::new(&name, start, end)))
        } else {
            Err(input.error("Expected a valid attribute name"))
        }
    }
}

/// Whether the punctuation after `word` starts the next attribute, like `:if` in
/// `<input disabled :if={show} />`, instead of continuing the name, like `:click` in
/// `x-on:click`. The tokens are the same in both; only whitespace tells them apart.
///
/// `opening` is the tag's `<`. Everything written in the same place as the tag comes
/// after it in the file. A word that comes before it was written somewhere else: in
/// `$prefix-id` from a `macro_rules!` macro that is used above the place it's written
/// (through a path), `$prefix` is at the call, and the `-` further down, in the macro.
/// The positions of the two are then in order, with lines between them, and say
/// nothing about whitespace.
fn starts_new_attribute(input: ParseStream, word: Span, opening: Span) -> bool {
    let is_name_punctuation = input.peek(Token![-])
        || input.peek(Token![:])
        || input.peek(Token![@])
        || input.peek(Token![.]);
    if !is_name_punctuation {
        return false;
    }
    let written_with_the_tag = whitespace_between(opening, word).is_some();
    match whitespace_between(word, input.span()).filter(|_| written_with_the_tag) {
        Some(whitespace) => whitespace,
        // Without positions, what can be told from the tokens: `@` only ever starts
        // a name, and `:if={…}` and `:for={…}` are the pseudo-attributes
        None => input.peek(Token![@]) || is_if_or_for(input),
    }
}

/// `:if={…}` or `:for={…}`, without consuming it.
fn is_if_or_for(input: ParseStream) -> bool {
    let input = input.fork();
    input.parse::<Token![:]>().is_ok()
        && (input.parse::<Token![if]>().is_ok() || input.parse::<Token![for]>().is_ok())
        && input.parse::<Token![=]>().is_ok()
        && input.peek(Brace)
}

/// Whether there's whitespace (or a comment) between two tokens, `first` being the
/// earlier one: its end and the start of `second` are different places in the source.
///
/// `None` when the positions can't tell:
/// - Tokens that a `macro_rules!` macro put together were written in different places,
///   maybe in different files, so the second can even come "before" the first.
/// - A span without a position has line 0 (lines start at 1). The compiler gives
///   positions to macros since Rust 1.88, the `rust-version` of this crate.
fn whitespace_between(first: Span, second: Span) -> Option<bool> {
    let (end, start) = (first.end(), second.start());
    let known = end.line > 0 && start.line > 0;
    let in_order = (end.line, end.column) <= (start.line, start.column);
    if !known || !in_order || first.file() != second.file() {
        return None;
    }
    Some((end.line, end.column) != (start.line, start.column))
}

impl Parse for AttrValue {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Brace) {
            let content_brackets;
            braced!(content_brackets in input);
            let content_expr: Expr = content_brackets.parse()?;
            Ok(AttrValue::Expression(content_expr))
        } else {
            let string: InterpolatedString = input.parse()?;
            let span = string.lit.span();
            match string.segments.as_slice() {
                [] => Ok(AttrValue::Literal(LitStr::new("", span))),
                [InterpolatedSegment::Str(text)] => Ok(AttrValue::Literal(LitStr::new(text, span))),
                _ => Ok(AttrValue::Interpolated(string)),
            }
        }
    }
}

impl Parse for ForExpr {
    fn parse(input: ParseStream) -> Result<Self> {
        let pat: Pat = Pat::parse_single(input)?;
        let _: Token![in] = input.parse()?;
        let collection: Expr = input.parse()?;
        Ok(ForExpr { pat, collection })
    }
}

impl Parse for NodeCollection {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut nodes = Vec::new();
        while !input.is_empty() {
            nodes.push(input.parse()?);
        }
        Ok(NodeCollection::Nodes(nodes))
    }
}

/// Splits a string literal into text and `{expression}`/`{expression:spec}` parts.
/// `{{` and `}}` are literal braces, as in `format!` strings.
impl Parse for InterpolatedString {
    fn parse(input: ParseStream) -> Result<Self> {
        let lit: LitStr = input.parse()?;
        let value = lit.value();
        let error = |message: String| syn::Error::new(lit.span(), message);

        let mut segments = Vec::new();
        let mut is_format_string = true;
        let mut text = String::new();
        let mut chars = value.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' if chars.next_if_eq(&'{').is_some() => text.push('{'),
                '}' if chars.next_if_eq(&'}').is_some() => text.push('}'),
                '{' => {
                    let mut content = String::new();
                    loop {
                        match chars.next() {
                            Some('}') => break,
                            Some(c) => content.push(c),
                            None => {
                                return Err(error(
                                    "unmatched `{`; use `{{` for a literal brace".to_owned(),
                                ));
                            }
                        }
                    }
                    let (expr, spec) =
                        parse_interpolation(&content, lit.span()).ok_or_else(|| {
                            error(format!(
                                "invalid expression `{{{content}}}`; \
                             use `{{{{` and `}}}}` for literal braces"
                            ))
                        })?;
                    let expr_text = match &spec {
                        Some(spec) => &content[..content.len() - spec.len() - 1],
                        None => &content,
                    };
                    is_format_string &= is_identifier(&expr, expr_text);
                    if !text.is_empty() {
                        segments.push(InterpolatedSegment::Str(std::mem::take(&mut text)));
                    }
                    segments.push(InterpolatedSegment::Expr {
                        expr: Box::new(expr),
                        spec,
                    });
                }
                '}' => {
                    return Err(error(
                        "unmatched `}`; use `}}` for a literal brace".to_owned(),
                    ));
                }
                c => text.push(c),
            }
        }
        if !text.is_empty() {
            segments.push(InterpolatedSegment::Str(text));
        }
        Ok(InterpolatedString {
            lit,
            segments,
            is_format_string,
        })
    }
}

/// Parses `expression` or `expression:spec`. The spec starts after the last
/// `:` that isn't part of a `::` path separator.
fn parse_interpolation(content: &str, span: Span) -> Option<(Expr, Option<String>)> {
    if let Ok(expr) = parse_expr_with_span(content, span) {
        return Some((expr, None));
    }
    let bytes = content.as_bytes();
    let colon = (0..bytes.len()).rev().find(|&i| {
        bytes[i] == b':' && bytes.get(i + 1) != Some(&b':') && (i == 0 || bytes[i - 1] != b':')
    })?;
    let spec = &content[colon + 1..];
    if !is_format_spec(spec) {
        return None;
    }
    let expr = parse_expr_with_span(&content[..colon], span).ok()?;
    Some((expr, Some(spec.to_owned())))
}

/// Checks the `std::fmt` grammar, so that text after a `:` that isn't a spec
/// (`{ open: false }`) isn't mistaken for one:
/// `[[fill]align][sign]['#']['0'][width]['.' precision][type]`
fn is_format_spec(spec: &str) -> bool {
    fn is_align(c: char) -> bool {
        matches!(c, '<' | '^' | '>')
    }
    fn is_word(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    // count := integer | (integer | identifier) '$'
    fn strip_count(s: &str) -> &str {
        let word = s.find(|c| !is_word(c)).unwrap_or(s.len());
        if word > 0 && s[word..].starts_with('$') {
            return &s[word + 1..];
        }
        s.trim_start_matches(|c: char| c.is_ascii_digit())
    }

    let mut s = spec;
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(fill), Some(align)) if is_align(align) => s = &s[fill.len_utf8() + 1..],
        (Some(align), _) if is_align(align) => s = &s[1..],
        _ => {}
    }
    s = s.strip_prefix(['+', '-']).unwrap_or(s);
    s = s.strip_prefix('#').unwrap_or(s);
    s = s.strip_prefix('0').unwrap_or(s);
    s = strip_count(s);
    if let Some(precision) = s.strip_prefix('.') {
        s = precision
            .strip_prefix('*')
            .unwrap_or_else(|| strip_count(precision));
    }
    // type: empty, `?`, `x?`, `X?`, or a trait name like `x` or `e`
    let ty = s.strip_suffix('?').unwrap_or(s);
    ty.is_empty() || (ty.chars().all(is_word) && !ty.starts_with(|c: char| c.is_ascii_digit()))
}

/// Tokens parsed from a string get `Span::call_site()`, so errors in them would
/// point at the whole macro. Give them the span of the literal they came from.
fn parse_expr_with_span(code: &str, span: Span) -> Result<Expr> {
    fn respan(tokens: TokenStream2, span: Span) -> TokenStream2 {
        tokens
            .into_iter()
            .map(|token| match token {
                TokenTree::Group(group) => {
                    let mut new = Group::new(group.delimiter(), respan(group.stream(), span));
                    new.set_span(span);
                    TokenTree::Group(new)
                }
                mut other => {
                    other.set_span(span);
                    other
                }
            })
            .collect()
    }
    let tokens: TokenStream2 = syn::parse_str(code)?;
    syn::parse2(respan(tokens, span))
}

/// Whether `format!` would accept `text` as an inline argument: a plain
/// identifier, written without whitespace.
fn is_identifier(expr: &Expr, text: &str) -> bool {
    matches!(expr, Expr::Path(path) if path.qself.is_none() && path.path.get_ident().is_some())
        && text.chars().all(|c| c.is_alphanumeric() || c == '_')
}
