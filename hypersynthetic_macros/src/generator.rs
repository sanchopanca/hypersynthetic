use proc_macro2::{Ident, Span, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};
use syn::{LitStr, spanned::Spanned};

use crate::{
    attributes::{
        AttrName, AttrValue, ForExpr, InterpolatedSegment, InterpolatedString, RegularAttribute,
    },
    nodes::{Node, NodeCollection, for_attribute, if_attribute, regular_attributes},
    utils::{BUILD_METHOD, extract_ident_from_path},
};

/// Identifier for a variable declared by the generated code.
///
/// `Span::mixed_site()` gives local variables `macro_rules!`-style hygiene: they are
/// invisible to user code passed into the macro, so they can't shadow user variables.
fn internal_ident(name: &str) -> Ident {
    Ident::new(name, Span::mixed_site())
}

pub fn generate_nodes(NodeCollection::Nodes(nodes): NodeCollection) -> TokenStream2 {
    let target = internal_ident("__hs_nodes");
    let statements = nodes.into_iter().map(|node| generate_node(node, &target));

    quote! {
        {
            let mut #target = ::std::vec::Vec::new();
            #(#statements)*
            ::hypersynthetic::HtmlFragment::new(#target)
        }
    }
}

/// Statements that add the node to the `target` vector.
fn generate_node(node: Node, target: &Ident) -> TokenStream2 {
    match node {
        Node::Element(element) => {
            let tag_name = element.name.value();
            let self_closing = element.self_closing;
            let children: TokenStream2 = generate_nodes(NodeCollection::Nodes(element.children));
            let attributes_target = internal_ident("__hs_attributes");
            let attributes: Vec<TokenStream2> = regular_attributes(&element.attributes)
                .map(|attr| generate_attribute(attr, &attributes_target))
                .collect();
            let attribute_count = attributes.len();
            let push = quote! {
                #target.push(::hypersynthetic::Node::Element(::hypersynthetic::ElementData {
                    tag_name: ::std::borrow::Cow::Borrowed(#tag_name),
                    attributes: {
                        let mut #attributes_target = ::std::vec::Vec::with_capacity(#attribute_count);
                        #(#attributes)*
                        #attributes_target
                    },
                    children: #children,
                    self_closing: #self_closing,
                }));
            };
            wrap_in_for_and_if(
                push,
                for_attribute(&element.attributes),
                if_attribute(&element.attributes),
            )
        }
        Node::Text(text) => {
            let text = match text.literal() {
                // Escaped now, with the same function the runtime uses, so the
                // escaped text can be borrowed instead of copied on every render
                Some(literal) => {
                    let escaped: &str = &htmlize::escape_text(literal);
                    quote! { ::std::borrow::Cow::Borrowed(#escaped) }
                }
                None => {
                    let text = generate_format(&text);
                    quote! { ::hypersynthetic::escape_text(#text) }
                }
            };
            quote! {
                #target.push(::hypersynthetic::Node::Text(#text));
            }
        }
        // Already checked by the parser: literal code, no values
        Node::RawText(text) => {
            quote! {
                #target.push(::hypersynthetic::Node::Text(::std::borrow::Cow::Borrowed(#text)));
            }
        }
        // See `hypersynthetic::__private` for how fragments and other values are told apart
        Node::Expression(expr) => render_expression(&expr, true, target),
        Node::UnescapedExpression(expr) => render_expression(&expr, false, target),
        Node::DocType => {
            quote! {
                #target.push(::hypersynthetic::Node::DocType);
            }
        }
        Node::Component(component) => {
            let component_name = &component.name;
            // Where rustc reports what's wrong with the component call as a whole: a
            // prop that is missing is an error at the `.build()` call (typed-builder
            // gives that method a parameter of an error type), and `.build()` has no
            // token in the template. Without a span of its own it would be the whole
            // `html!`. This one is at the component's name, the last one in a path,
            // since a method's error underlines one token.
            // The tokens' expression has to start and end there too: rustc puts some
            // labels on the call and its receiver, from the first token to the last.
            // `resolved_at` makes them the macro's tokens again, only located at the
            // name: rustc doesn't suggest edits to code from a macro, and its
            // suggestion here would be `<Card(/* … */)>`.
            let span = extract_ident_from_path(component_name)
                .span()
                .resolved_at(Span::mixed_site());
            // The props are set one after another on the builder: each step is an
            // expression that gives the builder for the next one
            let mut builder = quote_spanned! { span=>
                ::hypersynthetic::component::component_props_builder(&#component_name)
            };
            for attr in regular_attributes(&component.props) {
                let setter = match &attr.name {
                    // A raw identifier (`r#type`), so that props can be named
                    // after keywords: `r#title` is the same name as `title`, and
                    // which names are keywords depends on the edition, so all of
                    // them are raw. `new_raw` panics if the name isn't one that
                    // can be raw: `validate_prop_names` in the parser checks it.
                    AttrName::Literal(name) => Ident::new_raw(&name.value(), name.lit.span()),
                    AttrName::Expression(_) => {
                        unreachable!("rejected by the parser in validate_prop_names")
                    }
                };

                builder = match &attr.value {
                    Some(AttrValue::Literal(value)) => {
                        set_string_prop(builder, &setter, StringProp::Literal(value), span)
                    }
                    Some(AttrValue::Interpolated(string)) => {
                        set_string_prop(builder, &setter, StringProp::Interpolated(string), span)
                    }
                    Some(AttrValue::Expression(expr)) => quote! { #builder.#setter(#expr) },
                    // `<C disabled />` is short for `<C disabled={true} />`
                    None => {
                        let value = quote::quote_spanned! { setter.span()=> true };
                        quote! { #builder.#setter(#value) }
                    }
                };
            }

            // Children go to the component's `children` prop. Without children it
            // isn't set and defaults to an empty fragment. A component without a
            // `children` parameter has no such setter, which makes children an error.
            let children_call = if component.children.is_empty() {
                quote! {}
            } else {
                let children = generate_nodes(NodeCollection::Nodes(component.children));
                let setter = Ident::new("children", component_name.span());
                quote! { .#setter(#children) }
            };

            let build = Ident::new(BUILD_METHOD, span);
            let view = quote_spanned! { span=>
                ::hypersynthetic::component::component_view(
                    &#component_name,
                    #builder
                        #children_call
                        .#build()
                )
            };
            let extend = quote! {
                #target.extend(#view.into_nodes());
            };
            wrap_in_for_and_if(
                extend,
                for_attribute(&component.props),
                if_attribute(&component.props),
            )
        }
    }
}

/// Puts the statements in the `:for` loop, and that in the `:if` condition, so the
/// condition is checked once, before the loop.
fn wrap_in_for_and_if(
    statements: TokenStream2,
    for_attribute: Option<&ForExpr>,
    if_attribute: Option<&syn::Expr>,
) -> TokenStream2 {
    let statements = match for_attribute {
        Some(ForExpr { pat, collection }) => quote! {
            for #pat in #collection {
                #statements
            }
        },
        None => statements,
    };
    match if_attribute {
        Some(condition) => quote! {
            if #condition {
                #statements
            }
        },
        None => statements,
    }
}

/// A string written in the template as the value of a prop.
enum StringProp<'a> {
    /// `text="Hello"`
    Literal(&'a LitStr),
    /// `text="Hello {name}"`
    Interpolated(&'a InterpolatedString),
}

/// An expression that sets a prop to a string on `builder`, and gives the builder
/// that comes out.
///
/// The string becomes a `&str` or a `String`, whichever the prop's setter takes: see
/// `PropType` in `hypersynthetic::__private`. The setter is written twice. The first
/// time in a closure that is never called, which is only there for its type: it says
/// what the setter takes. The second time for real.
///
/// `span` is the one the component call has, for the `match` that starts the
/// expression: see where it's made.
fn set_string_prop(
    builder: TokenStream2,
    setter: &Ident,
    string: StringProp,
    span: Span,
) -> TokenStream2 {
    let builder_var = internal_ident("__hs_builder");
    let source_var = internal_ident("__hs_string");
    let literal_span = match string {
        StringProp::Literal(lit) => lit.span(),
        StringProp::Interpolated(string) => string.lit.span(),
    };
    // A value of the wrong type (`count="three"`) is reported where the value is used,
    // so that place points at the string
    let value_var = Ident::new("__hs_value", Span::mixed_site().located_at(literal_span));
    let prop_type = quote! {
        (&&&::hypersynthetic::__private::prop_type(
            &#builder_var,
            |#builder_var, #value_var| #builder_var.#setter(#value_var),
        ))
    };

    match string {
        StringProp::Literal(lit) => quote_spanned! { span=>
            match #builder {
                #builder_var => {
                    let #value_var = {
                        use ::hypersynthetic::__private::{
                            LiteralAsGiven as _, LiteralForOther as _, LiteralForString as _,
                        };
                        #prop_type.literal(#lit)
                    };
                    #builder_var.#setter(#value_var)
                }
            }
        },
        // The `String` is made where the builder is, in the `match` head, and not in
        // the arm: what is created there lives until the end of the whole statement,
        // so a `&str` prop can borrow it while the component runs.
        StringProp::Interpolated(string) => {
            let format = generate_format(string);
            quote_spanned! { span=>
                match (#builder, &mut ::std::option::Option::Some(#format)) {
                    (#builder_var, #source_var) => {
                        let #value_var = {
                            use ::hypersynthetic::__private::{
                                InterpolatedAsGiven as _, InterpolatedForStr as _,
                                InterpolatedForOther as _,
                            };
                            #prop_type.interpolated(#source_var)
                        };
                        #builder_var.#setter(#value_var)
                    }
                }
            }
        }
    }
}

/// A statement that adds the attribute to the `target` vector.
fn generate_attribute(attr: &RegularAttribute, target: &Ident) -> TokenStream2 {
    let attr_name = match &attr.name {
        // Names and values written in the template are borrowed, not copied
        AttrName::Literal(name) => {
            let name = &name.lit;
            quote! { ::std::borrow::Cow::Borrowed(#name) }
        }
        // Not escaped: names are validated when rendering instead.
        AttrName::Expression(expr) => {
            quote! { ::std::borrow::Cow::Owned(::std::format!("{}", #expr)) }
        }
    };
    let push = |value: TokenStream2| {
        quote! {
            #target.push(::hypersynthetic::Attribute {
                name: #attr_name,
                value: #value,
            });
        }
    };

    // Values are stored unescaped and escaped when rendering
    match &attr.value {
        Some(AttrValue::Literal(value)) => {
            push(quote! { ::std::option::Option::Some(::std::borrow::Cow::Borrowed(#value)) })
        }
        Some(AttrValue::Interpolated(string)) => {
            let value = generate_format(string);
            push(quote! { ::std::option::Option::Some(::std::borrow::Cow::Owned(#value)) })
        }
        None => push(quote! { ::std::option::Option::None }),
        // A `None`, or `false` on a boolean attribute like `disabled`, leaves the
        // attribute out. See `hypersynthetic::__private` for how values are told apart.
        Some(AttrValue::Expression(expr)) => {
            let name = internal_ident("__hs_name");
            let value = internal_ident("__hs_value");
            // Errors about the method (e.g. the value isn't Display) are reported at
            // its name, so give it the expression's span
            let attribute_value = Ident::new("attribute_value", expr.span());
            quote! {
                {
                    use ::hypersynthetic::__private::{
                        RenderBool as _, RenderDisplay as _, RenderOption as _,
                    };
                    let #name: ::std::borrow::Cow<'static, str> = #attr_name;
                    if let ::std::option::Option::Some(#value) =
                        (&::hypersynthetic::__private::Render(&(#expr)))
                        .#attribute_value(&#name)
                    {
                        #target.push(::hypersynthetic::Attribute {
                            name: #name,
                            value: #value,
                        });
                    }
                }
            }
        }
    }
}

fn render_expression(expr: &syn::Expr, escape: bool, target: &Ident) -> TokenStream2 {
    // Errors about the method (e.g. the value isn't Display) are reported at its
    // name, so give it the expression's span
    let render = Ident::new("render", expr.span());
    // Only one of the traits is used, depending on the value's type, and the others
    // aren't reported: rustc doesn't lint code that belongs to another crate's macro.
    // The same goes for every `use` in this file. No `#[allow(unused_imports)]` then:
    // it would be an error in a crate that has `#![forbid(unused_imports)]`.
    quote! {
        {
            use ::hypersynthetic::__private::{
                RenderDisplay as _, RenderFragment as _, RenderOption as _,
            };
            (&::hypersynthetic::__private::Render(&(#expr))).#render(#escape, &mut #target);
        }
    }
}

/// A `format!` call that produces the string's value.
fn generate_format(string: &InterpolatedString) -> TokenStream2 {
    // Passing the literal unchanged lets rustc point errors at the exact
    // `{name}` inside it, which it can't do for a string we build.
    if string.is_format_string {
        let lit = &string.lit;
        return quote! { ::std::format!(#lit) };
    }

    let mut format_string = String::new();
    let mut args = Vec::new();
    for segment in &string.segments {
        match segment {
            InterpolatedSegment::Str(text) => {
                format_string.push_str(&text.replace('{', "{{").replace('}', "}}"));
            }
            InterpolatedSegment::Expr { expr, spec } => {
                format_string.push('{');
                if let Some(spec) = spec {
                    format_string.push(':');
                    format_string.push_str(spec);
                }
                format_string.push('}');
                args.push(expr);
            }
        }
    }
    let format_string = LitStr::new(&format_string, string.lit.span());
    quote! { ::std::format!(#format_string, #(#args),*) }
}
