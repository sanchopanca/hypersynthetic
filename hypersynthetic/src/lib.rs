//! # About Hypersynthetic
//!
//! Hypersynthetic is a library for writing HTML inside Rust.
//! It is inspired by JSX and HEEx templates, and tries to be different from Tera and Minijinja
//! by enabling [Locality of Behavior (LoB)](https://htmx.org/essays/locality-of-behaviour/)
//! and only allowing reusing HTML code via composition and not via inheritance.
//! It is suitable for building traditional web applications, where backend responds with HTML.
//!
//! Here is an example of what hypersynthetic can do:
//!
//! ```
//! use hypersynthetic::prelude::*;
//!
//! #[component]
//! fn TodoItem(text: &str, done: bool) -> HtmlFragment {
//!     let text_decoration = if done { "line-through" } else { "none" };
//!
//!     html! {
//!         <li style="text-decoration: {text_decoration};">
//!             {text}
//!         </li>
//!     }
//! }
//!
//! fn main() {
//!     let todo_list = vec![
//!         ("Buy Milk", true),
//!         ("Read Rust Book", false),
//!         ("Write Web App using html! macro", false),
//!     ];
//!
//!     let html_list = html! {
//!         <ul>
//!             <TodoItem :for={(text, done) in todo_list} text={text} done={done} />
//!         </ul>
//!     };
//!
//!     // ... Render `html_list` into your application.
//!     assert_eq!(html_list.to_string(),  "\
//!         <ul>\
//!             <li style=\"text-decoration: line-through;\">Buy Milk</li>\
//!             <li style=\"text-decoration: none;\">Read Rust Book</li>\
//!             <li style=\"text-decoration: none;\">Write Web App using html! macro</li>\
//!         </ul>"
//!     );
//! }
//! ```
//!
//! In this example:
//!
//! The TodoItem component displays a to-do item, striking it through if it's done.
//! The main function defines a list of to-dos and uses the :for attribute to loop over them,
//! rendering each one using the TodoItem component.
//!
//! See the [html] macro for the description of the syntax and [component](macro@component) macro for more details about using components
//!
//! ## Features
//!
//! - `rocket`: Enables integration with the Rocket web framework. It allows to return [HtmlFragment] from the route handlers and sets the response content type to `text/html`.
//! - `axum`: Enables integration with the Axum web framework. It allows to return [HtmlFragment] from the route handlers and sets the response content type to `text/html`.

#![warn(missing_docs)]

pub use class_list::{ClassList, ClassListMut};
pub use htmlize::{escape_attribute, escape_text};
pub use search::Descendants;

mod class_list;
mod search;

pub mod component;

#[doc(hidden)]
pub mod __private;

/// The component macro provides a way to define reusable and self-contained web components.
/// A component is a function that returns a [HtmlFragment]. The easiest way to create one is
/// [html] macro.
///
/// # Basic Usage
///
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn MyComponent(prop1: &str, prop2: i32) -> HtmlFragment {
///    html! {
///        <div>
///            <p>{prop1}</p>
///            <p>{prop2}</p>
///        </div>
///    }
/// }
///
/// // ...
///
/// # fn main() {
/// let html = html! {
///     <MyComponent prop1="Hello" prop2={42} />
/// };
/// # }
/// ```
///
/// A component name must start with an uppercase letter and it must return a [HtmlFragment]:
/// not a `Result` or an `Option` of one. What can fail is done before `html!` and passed
/// in as a prop, or the component returns a fragment that shows the error.
///
/// A component is a plain `fn`: an `async fn`, `unsafe fn`, `const fn` or `extern fn`
/// is a compile error, since [html] calls a component where its tag is, as an ordinary
/// function. It's also a free function, not one in an `impl` block: `#[component]`
/// generates a props struct next to the function, and an `impl` block can't hold one.
/// What a method would read from `self` is passed as a prop. A component that needs something from async code gets it as a prop:
/// `.await` it before `html!`, or in a prop's value (`<Profile user={load_user(id).await} />`).
///
/// **Note:** Components are designed to be used exclusively within the [html] macro using
/// the `<Component />` syntax. Direct function calls (e.g., `MyComponent(...)`) are not
/// supported.
///
/// # Props
/// Components accept properties, similar to function arguments.
/// These properties can be any Rust type, providing a type-safe way to pass data to components.
/// When calling a component from [html] macro, the properties are passed as html arguments.
/// The arguments can be in any order, it's not necessary for them to be in the same order as defined in the component function.
///
/// ## String props
/// A string written in the template is a value for a `&str` prop and for a `String`
/// prop alike, with or without `{...}` in it:
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn Greeting(text: &str, class: String) -> HtmlFragment {
///     html! { <p class={class}>{text}</p> }
/// }
///
/// # fn main() {
/// let name = "World";
/// let html = html! {
///     <Greeting text="Hello" class="plain" />
///     <Greeting text="Hello {name}" class="to-{name}" />
/// };
/// assert_eq!(
///     html.to_string(),
///     r#"<p class="plain">Hello</p><p class="to-World">Hello World</p>"#
/// );
/// # }
/// ```
/// A prop of another type that holds a string, like `Cow<'_, str>` or `Box<str>`, takes
/// them with `#[builder(setter(into))]`, described below.
///
/// ## Optional props
/// Props are set through a builder generated by [typed_builder](https://docs.rs/typed-builder),
/// and a `#[builder(...)]` attribute on a parameter configures its setter.
/// `default` makes a prop optional, and `setter(into)` accepts anything that converts into its type:
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn Badge(
///     text: &str,
///     #[builder(default = "info".to_owned(), setter(into))] kind: String,
///     #[builder(default)] count: u32,
/// ) -> HtmlFragment {
///     html! { <span class="badge {kind}">{text}" "{count}</span> }
/// }
///
/// # fn main() {
/// let html = html! {
///     <Badge text="New" />
///     <Badge text="Errors" kind="danger" count={3} />
/// };
/// assert_eq!(
///     html.to_string(),
///     r#"<span class="badge info">New 0</span><span class="badge danger">Errors 3</span>"#
/// );
/// # }
/// ```
///
/// ## Boolean props
/// Like boolean attributes in HTML, a prop written without a value is `true`:
/// `<Button disabled />` is short for `<Button disabled={true} />`.
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn Button(text: &str, #[builder(default)] disabled: bool) -> HtmlFragment {
///     html! { <button :if={!disabled}>{text}</button> }
/// }
///
/// # fn main() {
/// let html = html! {
///     <Button text="Save" />
///     <Button text="Delete" disabled />
/// };
/// assert_eq!(html.to_string(), "<button>Save</button>");
/// # }
/// ```
///
/// ## Props named like keywords
/// A prop can have the name of a Rust keyword, like HTML's `type` and `for`. The
/// parameter is written as a raw identifier (`r#type`), and the prop like the attribute:
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn Field(r#type: &str, r#for: &str) -> HtmlFragment {
///     html! { <input type={r#type} form={r#for} /> }
/// }
///
/// # fn main() {
/// let html = html! { <Field type="email" for="signup" /> };
/// assert_eq!(html.to_string(), r#"<input type="email" form="signup" />"#);
/// # }
/// ```
/// The `r#` is only for Rust code: the parameter, and the places that use it as a
/// variable. Inside `html!` the prop is `type`, and `<Field r#type="email" />` is a
/// compile error.
///
/// ## Props that borrow
/// A prop can borrow, as `&str` does, and its lifetime doesn't have to be named. A
/// type that has a lifetime of its own has to show it, though, with `'_` or a name:
/// `Cow<'_, str>` and not `Cow<str>`, and `Page<'_>` for a `struct Page<'a>`.
/// ```
/// # use hypersynthetic::prelude::*;
/// use std::borrow::Cow;
///
/// struct Page<'a> {
///     title: &'a str,
/// }
///
/// #[component]
/// fn Header(page: &Page<'_>, note: Cow<'_, str>) -> HtmlFragment {
///     html! { <h1>{page.title}</h1><small>{note}</small> }
/// }
///
/// # fn main() {
/// let page = Page { title: "Home" };
/// let html = html! { <Header page={&page} note={Cow::Borrowed("draft")} /> };
/// assert_eq!(html.to_string(), "<h1>Home</h1><small>draft</small>");
/// # }
/// ```
/// A function may leave such a lifetime out (`page: &Page`), but props are the fields
/// of a struct, where it has to be written, and `#[component]` can only add the ones
/// it can see: it can't tell that `Page` has one. The compiler reports "implicit
/// elided lifetime not allowed here" and "missing lifetime specifier", more than once.
/// Of its suggestions, `Page<'_>` is the one to take. One that has a lifetime `'a`
/// which isn't in your code is about a name `#[component]` generated: write `'_` there
/// too.
///
/// ## Generic components
/// A component can have type, const and lifetime parameters, like any function. A type
/// that a prop has is known from the prop's value. One that no value can tell is
/// written in the tag, the way a function call would give it (`zero::<u32>()`):
/// ```
/// # use hypersynthetic::prelude::*;
/// use std::fmt::Display;
///
/// #[component]
/// fn Shows<T: Display>(value: T) -> HtmlFragment {
///     html! { <b>{value}</b> }
/// }
///
/// #[component]
/// fn Zero<T: Default + Display>() -> HtmlFragment {
///     html! { <i>{T::default()}</i> }
/// }
///
/// #[component]
/// fn Stars<const N: usize>() -> HtmlFragment {
///     html! { <span>{"*".repeat(N)}</span> }
/// }
///
/// # fn main() {
/// let html = html! {
///     <Shows value={1.5} />
///     <Zero::<u32> />
///     <Stars::<3> />
///     <Zero<bool> />
/// };
/// assert_eq!(html.to_string(), "<b>1.5</b><i>0</i><span>***</span><i>false</i>");
/// # }
/// ```
/// The `::` before `<` can be left out, as in the last tag: Rust needs it in a call to
/// tell type arguments from comparisons, and a tag has no comparisons. Without the
/// arguments, `<Zero />` is the compiler's "type annotations needed".
///
/// A closing tag doesn't need the arguments: `<Frame::<u32>>"content"</Frame>`. It can
/// repeat them (`</Frame::<u32>>`), and then they have to be the same.
///
/// # Children
///
/// The content between a component's tags is passed to its parameter named `children`,
/// which must be an [HtmlFragment]. It can be anywhere in the parameter list.
///
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn OrangeDiv(children: HtmlFragment) -> HtmlFragment {
///     html! {
///         <div class="orange round">{children}</div>
///     }
/// }
///
/// # fn main() {
/// let data = "Hello, world!";
/// let result = html! {
///     <OrangeDiv>
///         <p>{ data }</p>
///     </OrangeDiv>
/// };
///
/// assert_eq!(
///     result.to_string(),
///     r#"<div class="orange round"><p>Hello, world!</p></div>"#
/// );
/// # }
/// ```
///
/// `children` is a prop like any other, with two differences:
///
/// - The content between the tags is passed as `children`, and an existing fragment can
///   also be passed as an attribute: `<OrangeDiv children={content} />`. Giving both is a
///   compile error.
/// - It's optional: without content or a `children` attribute, it's an empty fragment.
///
/// ```
/// # use hypersynthetic::prelude::*;
/// # #[component]
/// # fn OrangeDiv(children: HtmlFragment) -> HtmlFragment {
/// #     html! { <div class="orange round">{children}</div> }
/// # }
/// # fn main() {
/// let content = html! { <p>"Hello"</p> };
/// let result = html! {
///     <OrangeDiv><p>"Hello"</p></OrangeDiv>
///     <OrangeDiv children={content} />
///     <OrangeDiv />
/// };
///
/// assert_eq!(
///     result.to_string(),
///     "<div class=\"orange round\"><p>Hello</p></div>\
///      <div class=\"orange round\"><p>Hello</p></div>\
///      <div class=\"orange round\"></div>"
/// );
/// # }
/// ```
///
/// Other [HtmlFragment] parameters are ordinary props, so a component can take several
/// pieces of HTML:
///
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn Page(header: HtmlFragment, children: HtmlFragment) -> HtmlFragment {
///     html! { <header>{header}</header><main>{children}</main> }
/// }
///
/// # fn main() {
/// let page = html! {
///     <Page header={html! { <h1>"Title"</h1> }}>
///         <p>"Text"</p>
///     </Page>
/// };
/// assert_eq!(
///     page.to_string(),
///     "<header><h1>Title</h1></header><main><p>Text</p></main>"
/// );
/// # }
/// ```
///
/// Content between the tags of a component without a `children` parameter is a compile
/// error: "no method named `children` found for struct `CardPropsBuilder`". If a component
/// accepts children but doesn't use them, keep the name `children` and add
/// `#[allow(unused_variables)]` to the parameter: `_children` wouldn't receive them.
///
/// `children` is only special for components. On HTML elements, `<div children="...">`
/// is an ordinary attribute.
///
/// # Attributes and lints
///
/// `#[component]` makes two things of the function: a function with the same name,
/// which [html] calls, and a struct that holds its props. Attributes written on the
/// component go where they mean something:
///
/// - Doc comments, `#[deprecated]` and `#[must_use]` describe the component.
/// - Lint levels (`#[allow]`, `#[expect]`, `#[warn]`, `#[deny]`, `#[forbid]`) cover
///   all of it: the name, the parameters, the body and the props.
/// - The rest (`#[inline]`, ...) is about the body.
///
/// To the compiler and to clippy a component is the function you wrote. One that
/// nothing uses is reported as "function `Banner` is never used", and an attribute
/// answers that as it would on any function:
/// ```
/// # #![deny(dead_code, unfulfilled_lint_expectations)]
/// # use hypersynthetic::prelude::*;
/// #[component]
/// #[expect(dead_code, reason = "for the next release")]
/// fn Banner(text: &str) -> HtmlFragment {
///     html! { <aside>{text}</aside> }
/// }
/// # fn main() {}
/// ```
/// A component doesn't need `#[must_use]`: [HtmlFragment] is a `#[must_use]` type, so
/// clippy's `must_use_candidate` doesn't ask for it, and a bare `#[must_use]` on the
/// component is clippy's `double_must_use`. One with a reason
/// (`#[must_use = "…"]`) is fine. Clippy's `needless_pass_by_value`, from its
/// `pedantic` group, can say that a prop could be a
/// reference, as for any function, but not about `children`: the content between the
/// tags is passed by value. A `children` that the component never uses is reported
/// as an unused variable.
///
/// One thing no attribute on a component reaches: a prop whose name isn't snake case
/// (`Title: &str`) gets two warnings about the setter generated for it, "method
/// `Title` should have a snake case name" and the same for "variable `Title`".
/// `#![allow(non_snake_case)]` in the module silences them.
///
/// Two lints can't be forbidden around a component: `dead_code` and `non_snake_case`.
/// The code `#[component]` generates allows them where they don't apply to what you
/// wrote (a component's name isn't snake case, and its props are only read through
/// it), and nothing can allow a lint under a `forbid`. So `#![forbid(dead_code)]` in
/// the crate, or in a module with a component, is error E0453 "allow(dead_code)
/// incompatible with previous forbid" at `#[component]`. The same goes for
/// `#![forbid(non_snake_case)]`, and for `#[forbid(non_snake_case)]` on the component
/// itself. Forbidding the `unused` group, which has `dead_code` in it, is a
/// warning for now, which says it will become an error. `deny` makes the lints errors
/// just the same, and works:
/// ```
/// #![deny(dead_code, non_snake_case)]
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn Banner(text: &str) -> HtmlFragment {
///     html! { <aside>{text}</aside> }
/// }
/// # fn main() {
/// #     let _ = html! { <Banner text="Hi" /> };
/// # }
/// ```
pub use hypersynthetic_macros::component;

/// The `html` macro allows to construct html fragments in Rust.
/// It mostly follows the same syntax as HTML with the following exceptions:
///
/// 1. Only void elements (`br`, `img`, `input`, ...) can be left without a closing tag.
///    Both `<br>` and `<br />` work, and each is rendered the way it's written.
///    `</br>` is a compile error: it's an error in HTML too, which browsers hide by
///    reading it as a second `<br>`. HTML also lets some closing tags be left out, like
///    `</li>` and `</p>`. Here they're required.
///
/// 2. Bare text is not (yet) allowed. Instead you should put a string literal inside an expression
///    like `<span>{"text"}</span>`. Alternatively, for convenience, you can use the string literal
///    directly like `<span>"text"</span>`. But the latter syntax is likely to change in the future.
///    See this [github issue](https://github.com/sanchopanca/hypersynthetic/issues/3) for details.
///
/// 3. A tag whose name starts with an uppercase letter is a [component](macro@component),
///    not an element: `<DIV>` looks for a component named `DIV`, and `</DIV>` doesn't
///    close a `<div>`. Start element names with a lowercase letter. A name with a hyphen
///    is the exception: a component's name can't have one, so `<My-widget>` is the
///    custom element `my-widget`, as in HTML. A custom element's name can also have
///    digits and dots (`<my-1st-widget>`, `<x-icon.v2>`), and as in HTML whitespace
///    ends it: `<x-icon .v2>` is the element `x-icon` with the attribute `.v2`.
///    Apart from that, the case of a name works as in HTML: a closing tag is matched
///    to its opening tag ignoring ASCII case, and the element is rendered with the
///    name in its opening tag.
///    ```
///    # use hypersynthetic::html;
///    let svg = html! { <svg><foreignObject>"text"</foreignobject></svg> };
///    assert_eq!(svg.to_string(), "<svg><foreignObject>text</foreignObject></svg>");
///    let widget = html! { <my-widget>"text"</My-widget> };
///    assert_eq!(widget.to_string(), "<my-widget>text</my-widget>");
///    ```
///
/// With gotchas out the way, here are the features:
///
/// # Dynamic content
/// An expression that implements Display trait (or just ToString trait) inside curly braces (`{expression}`)
/// will be substituted with the result of .to_string() call, applying html escaping.
/// To avoid escaping, wrap the expression in double curly braces: `{{expression}}` (not available in string literals,
/// see an example below).
///
/// An [HtmlFragment] is inserted as HTML in both cases, so templates can be composed:
/// ```
/// # use hypersynthetic::html;
/// let item = html! { <b>"bold"</b> };
/// let list = html! {
///     <p>{item}</p>
/// };
/// assert_eq!(list.to_string(), "<p><b>bold</b></p>");
/// ```
///
/// The same goes for everything else that is HTML: a [Node], an [ElementData], and any
/// of the three behind a reference, a `Box`, an `Rc` or an `Arc`. So what the methods
/// for finding elements return can go straight into another template:
/// ```
/// # use hypersynthetic::html;
/// let page = html! { <main><p id="intro">"Hello"</p><p>"More"</p></main> };
/// let summary = html! {
///     <aside>{page.get_element_by_id("intro")}</aside>
/// };
/// assert_eq!(summary.to_string(), r#"<aside><p id="intro">Hello</p></aside>"#);
/// ```
/// To show markup as text instead, turn it into a string first:
/// `{fragment.to_string()}` is escaped like any other string.
///
/// An [Option] renders the value inside `Some` the same way, and nothing for `None`:
/// ```
/// # use hypersynthetic::html;
/// let subtitle: Option<&str> = None;
/// let badge = Some(html! { <b>"new"</b> });
/// let header = html! {
///     <h1>"Title"{badge}</h1>
///     <h2>{subtitle}</h2>
/// };
/// assert_eq!(header.to_string(), "<h1>Title<b>new</b></h1><h2></h2>");
/// ```
///
/// Here are the places where an expression can be used:
/// 1. As a child of an element.
/// ```
/// # use hypersynthetic::html;
/// let txt = "Text";
/// let div = html! {
///     <div>{txt}</div>
/// };
/// assert_eq!(div.to_string(), "<div>Text</div>");
///
/// let span = html! {
///     <span>{txt}{txt}</span>
/// };
/// assert_eq!(span.to_string(), "<span>TextText</span>");
/// ```
///
/// 2. In an attribute value or its part.
/// ```
/// # use hypersynthetic::html;
/// let cls = "header";
/// let div = html! {
///     <div class={cls}>{"Breaking news"}</div>
/// };
/// assert_eq!(div.to_string(), r#"<div class="header">Breaking news</div>"#);
///
/// let id = 42;
/// let span = html! {
///     <span id="header-{id}">{"Breaking news"}</span>
/// };
///
/// assert_eq!(span.to_string(), r#"<span id="header-42">Breaking news</span>"#);
/// ```
///
/// An [Option] value leaves the attribute out when it's `None`:
/// ```
/// # use hypersynthetic::html;
/// let title: Option<&str> = None;
/// let link = html! { <a href="/" title={title}>"Home"</a> };
/// assert_eq!(link.to_string(), r#"<a href="/">Home</a>"#);
/// ```
///
/// HTML boolean attributes like `disabled`, `checked` or `hidden` are on whenever
/// they're present, even as `disabled="false"`. So on them, a [bool] value decides whether
/// the attribute is there. On other attributes, a `bool` is written as `"true"` or `"false"`,
/// which is what `aria-expanded` or htmx's `hx-boost` expect:
/// ```
/// # use hypersynthetic::html;
/// let busy = false;
/// let open = false;
/// let button = html! {
///     <button disabled={busy} aria-expanded={open}>"Menu"</button>
/// };
/// assert_eq!(button.to_string(), r#"<button aria-expanded="false">Menu</button>"#);
/// ```
/// An `Option<bool>` is a `bool` that may be missing: `None` leaves the attribute out,
/// as it does for any value, and `Some(flag)` is rendered like `flag`. So on `disabled`
/// both `None` and `Some(false)` mean "not there", and on `aria-pressed` they're
/// different: no attribute, and `aria-pressed="false"`.
/// ```
/// # use hypersynthetic::html;
/// let disabled: Option<bool> = Some(false);
/// let pressed: Option<bool> = None;
/// let button = html! {
///     <button disabled={disabled} aria-pressed={pressed}>"Save"</button>
/// };
/// assert_eq!(button.to_string(), "<button>Save</button>");
/// ```
/// A `bool` behind a reference, a `Box`, an `Rc` or an `Arc` is treated like the `bool`.
///
/// For boolean attributes of custom elements, which hypersynthetic doesn't know about,
/// use an `Option`: `my-flag={on.then_some("")}`.
///
/// 3. In an attribute name.
/// ```
/// # use hypersynthetic::html;
/// let method = "hx-get";
/// let div = html! {
///     <button {method}="/resources">{"Get 'em"}</button>
/// };
/// assert_eq!(div.to_string(), r#"<button hx-get="/resources">Get 'em</button>"#);
/// ```
///
/// Attribute names aren't escaped. Instead, an attribute whose name isn't valid HTML
/// (empty, or containing whitespace, control characters or any of `"'<>/=`) is not rendered.
/// ```
/// # use hypersynthetic::html;
/// let name = "x onclick=alert(1)";
/// let div = html! {
///     <div {name}="v" class="c"></div>
/// };
/// assert_eq!(div.to_string(), r#"<div class="c"></div>"#);
/// ```
///
/// 4. In a string literal.
/// ```
/// # use hypersynthetic::html;
/// let txt = "Hello";
/// let div = html! {
///     <div>"{txt} World"</div>
/// };
/// assert_eq!(div.to_string(), "<div>Hello World</div>");
/// ```
///
/// In string literals, both in text and in attribute values, the braces can contain
/// any expression, optionally followed by a [`format!`] spec:
/// ```
/// # use hypersynthetic::html;
/// struct Item { name: &'static str, price: f64 }
/// let item = Item { name: "Tea", price: 2.5 };
/// let p = html! {
///     <p data-price="{item.price:.2}">"{item.name}: {item.price:.2}"</p>
/// };
/// assert_eq!(p.to_string(), r#"<p data-price="2.50">Tea: 2.50</p>"#);
/// ```
///
/// ## Disabling escaping
/// To disable escaping, use double curly braces: `{{expression}}`.
/// ```
/// # use hypersynthetic::html;
/// let txt = "<span>I know what I'm doing</span>";
/// let div = html! {
///     <div>{{txt}}</div>
/// };
/// assert_eq!(div.to_string(), "<div><span>I know what I'm doing</span></div>");
/// ```
/// ### Disabling escaping doesn't work in string literals
/// Under the hood, hypersynthetic uses Rust built-in `format!` function which uses {{ and }} to escape { and }.
/// So this is what happens if you use double curly braces in a string literal:
/// ```
/// # use hypersynthetic::html;
/// let txt = "Hello";
/// let div = html! {
///     <div>"{{txt}} World"</div>
/// };
/// assert_eq!(div.to_string(), "<div>{txt} World</div>");
/// ```
///
/// The same rule applies in attribute values, which is how to write literal braces
/// there, e.g. for Alpine.js or htmx:
/// ```
/// # use hypersynthetic::html;
/// let count = 5;
/// let div = html! {
///     <div x-data="{{ open: false, count: {count} }}"></div>
/// };
/// assert_eq!(div.to_string(), r#"<div x-data="{ open: false, count: 5 }"></div>"#);
/// ```
///
/// # Attribute names
/// Names can contain `-`, `:`, `@` and `.`, and start with them, as htmx and Alpine.js
/// need: `hx-on::after-request`, `@click.outside`, `:class`. As in HTML, whitespace
/// ends a name: `x-on:click` is one attribute, and `x-data :class` is two. Whitespace
/// *after* `-`, `:`, `@` or `.` doesn't, so that a name put together by `macro_rules!`
/// (`data-$name`) stays whole: `data- x` is `data-x`, where HTML has two attributes.
/// Tag names follow the same rule.
/// ```
/// # use hypersynthetic::html;
/// let div = html! {
///     <div x-data :class="cls" x-on:click="open = true"></div>
/// };
/// assert_eq!(
///     div.to_string(),
///     r#"<div x-data :class="cls" x-on:click="open = true"></div>"#
/// );
/// ```
///
/// An element can have an attribute only once. In HTML a second one is an error that
/// browsers pass over in silence: they use the first and ignore the rest. Here it's a
/// compile error:
/// ```compile_fail
/// # use hypersynthetic::html;
/// // error: duplicate attribute `class`
/// let div = html! { <div class="card" class="wide"></div> };
/// ```
/// Write one attribute with the whole value instead: `class="card wide"`, or
/// `class="card {extra}"` when a part of it is computed. As in HTML, the case of a name
/// doesn't make it a different attribute: `ID` and `id` are duplicates too. Names that
/// are only known when the program runs (`{name}="value"`) aren't checked.
///
/// # Names that are Rust keywords
/// Element and attribute names in `html!` are HTML names, not Rust identifiers. The ones
/// that happen to be Rust keywords (`type`, `for`, `loop`, `async`, SVG's `<use>`) are
/// written as they are, **without `r#`**:
/// ```
/// # use hypersynthetic::html;
/// let form = html! {
///     <label for="email">"Email"</label>
///     <input type="email" id="email">
///     <video loop></video>
/// };
/// assert_eq!(
///     form.to_string(),
///     r#"<label for="email">Email</label><input type="email" id="email"><video loop></video>"#
/// );
/// ```
/// `r#` is never needed inside the macro, and it isn't removed: `<div r#type="x">` is a
/// `div` with an attribute called `r#type`.
///
/// # `<script>` and `<style>`
/// The content of these elements is JavaScript and CSS, not HTML: browsers don't decode
/// `&lt;` or `&amp;` there. So string literals in them are rendered as written, without
/// escaping (braces are still written `{{` and `}}`):
/// ```
/// # use hypersynthetic::html;
/// let style = html! {
///     <style>"a > b {{ color: red; }}"</style>
/// };
/// assert_eq!(style.to_string(), "<style>a > b { color: red; }</style>");
/// ```
///
/// HTML escaping can't make a value safe inside JavaScript or CSS, so `{expression}`,
/// and `{expression}` inside a string literal, are compile errors there. Insert values
/// unescaped with `{{expression}}`. When rendering, hypersynthetic makes sure the content
/// can't end the element early (it escapes `</script` and `<script`, or `</style`, the
/// way React does), but a value is still inserted as code: make sure it's safe as
/// JavaScript or CSS, for example by JSON-encoding strings.
/// ```
/// # use hypersynthetic::html;
/// let count = 5;
/// let script = html! {
///     <script>"let count = "{{count}}";"</script>
/// };
/// assert_eq!(script.to_string(), "<script>let count = 5;</script>");
/// ```
/// ```compile_fail
/// # use hypersynthetic::html;
/// let count = 5;
/// let script = html! {
///     <script>"let count = {count};"</script> // error: `<script>` content isn't HTML
/// };
/// ```
///
/// For the same reason, elements and components inside `<script>` or `<style>` are
/// compile errors: a browser reads everything up to `</script>` as code, so tags there
/// would be JavaScript or CSS syntax errors.
///
/// In a script, the guard replaces the `s` of `<script` and `</script` with `\u0073`,
/// and it does so in every `<script>`, whatever its `type`: a browser ends a script at
/// the first `</script` without looking at the type either. In JavaScript and in JSON
/// (`application/json`, `importmap`) `\u0073` means `s`, so what reads the script gets
/// back what was written. Other content has no such escape. In a script that holds a
/// template for a JavaScript library, `<script` and `</script` reach the library with
/// the `\u0073` in them:
/// ```
/// # use hypersynthetic::html;
/// let template = html! {
///     <script type="text/x-template">"<p>Hi</p><script>track()</script>"</script>
/// };
/// assert_eq!(
///     template.to_string(),
///     r#"<script type="text/x-template"><p>Hi</p><\u0073cript>track()</\u0073cript></script>"#
/// );
/// ```
/// HTML has no way to write `</script` inside a script, so nothing could render this
/// content as written. A template that contains a script belongs in a `<template>`
/// element, whose content is HTML:
/// ```
/// # use hypersynthetic::html;
/// let template = html! {
///     <template id="greeting"><p>"Hi"</p><script>"track()"</script></template>
/// };
/// assert_eq!(
///     template.to_string(),
///     r#"<template id="greeting"><p>Hi</p><script>track()</script></template>"#
/// );
/// ```
///
/// # Conditionals
/// A special pseudo-attribute `:if` is used to conditionally render an element.
/// ```
/// # use hypersynthetic::html;
/// let notify_user = true;
/// let div = html! {
///     <div :if={notify_user}>
///         <span>"You have been warned"</span>
///     </div>
/// };
/// assert_eq!(div.to_string(), "<div><span>You have been warned</span></div>");
///
/// let notify_user = false;
/// let div = html! {
///     <div :if={notify_user}>
///         <span>"You have been warned"</span>
///     </div>
/// };
/// assert_eq!(div.to_string(), "");
/// ```
///
/// To emulate `else` branch, reverse the condition:
/// ```
/// # use hypersynthetic::html;
/// let notify_user = false;
/// let div = html! {
///     <div :if={notify_user}>
///         <span>"Be careful"</span>
///     </div>
///     <div :if={!notify_user}>
///         <span>"You are safe"</span>
///     </div>
/// };
/// assert_eq!(div.to_string(), "<div><span>You are safe</span></div>");
/// ```
///
/// # Iteration
/// A special pseudo-attribute `:for` is used to iterate over an iterable object and create an element for each item.
/// ```
/// # use hypersynthetic::html;
/// let numbers = [1, 2];
/// let div = html! {
///     <div :for={n in numbers}>
///         <span>{n}</span>
///     </div>
/// };
/// assert_eq!(div.to_string(), "<div><span>1</span></div><div><span>2</span></div>");
///
/// let div = html! {
///     <input :for={n in numbers} type="text" value={n} />
/// };
/// assert_eq!(div.to_string(), r#"<input type="text" value="1" /><input type="text" value="2" />"#);
/// ```
///
/// Fragments can also be built in Rust code and collected into one:
/// ```
/// # use hypersynthetic::prelude::*;
/// let items = ["a", "b"];
/// let list: HtmlFragment = items.iter().map(|item| html! { <li>{item}</li> }).collect();
/// let ul = html! { <ul>{list}</ul> };
/// assert_eq!(ul.to_string(), "<ul><li>a</li><li>b</li></ul>");
/// ```
///
/// ## `:if` together with `:for`
/// When an element has both, `:if` is checked once, before the loop: it decides
/// whether the loop runs at all.
/// ```
/// # use hypersynthetic::html;
/// let show_list = false;
/// let items = html! {
///     <li :if={show_list} :for={n in [1, 2]}>{n}</li>
/// };
/// assert_eq!(items.to_string(), "");
/// ```
///
/// So the condition can't use the loop variable:
/// ```compile_fail
/// # use hypersynthetic::html;
/// let items = html! {
///     <li :for={n in [1, 2, 3, 4]} :if={n % 2 == 0}>{n}</li> // error: cannot find value `n`
/// };
/// ```
///
/// To skip some items, filter the iterator instead:
/// ```
/// # use hypersynthetic::html;
/// let items = html! {
///     <li :for={n in [1, 2, 3, 4].into_iter().filter(|n| n % 2 == 0)}>{n}</li>
/// };
/// assert_eq!(items.to_string(), "<li>2</li><li>4</li>");
/// ```
///
/// # Components
/// Components can be called as tags. Here is an example:
/// ```
/// # use hypersynthetic::prelude::*;
/// #[component]
/// fn MyDiv(text: &str) -> HtmlFragment {
///     html! {
///         <div>{text}</div>
///     }
/// }
/// fn main() {
///     let div = html! {
///         <div>
///             <MyDiv text="my text" />
///         </div>
///     };    
/// }
/// ```
/// See [component](macro@component) macro for more details.
pub use hypersynthetic_macros::html;

/// Everything needed to write templates and components: `use hypersynthetic::prelude::*;`
pub mod prelude {
    pub use crate::HtmlFragment;
    pub use crate::component::{Component, Props};
    pub use crate::{component, html};
}

use std::borrow::Cow;
use std::fmt;
use std::slice::Iter;
use std::slice::IterMut;
use std::sync::Arc;

/// A sequence of HTML nodes, as produced by [html!].
///
/// Build fragments with [html!], [HtmlFragment::new], `From<Vec<Node>>` or `collect()`,
/// and read or change them with [HtmlFragment::child_nodes],
/// [HtmlFragment::child_nodes_mut] or [HtmlFragment::iter_elements].
///
/// Cloning is cheap: the nodes are shared until one of the copies is changed, and only
/// then copied (copy-on-write). So inserting a fragment into another one with
/// `{fragment}` doesn't copy everything below it.
///
/// # Compared to the DOM
///
/// Fragments and elements work like a simplified DOM, with the same names in snake_case
/// where an operation means the same thing:
///
/// | DOM | hypersynthetic |
/// |---|---|
/// | `childNodes` | [child_nodes()](HtmlFragment::child_nodes), a slice |
/// | `firstChild`, `lastChild` | `child_nodes().first()`, `child_nodes().last()` |
/// | `children` (elements only) | [iter_elements()](HtmlFragment::iter_elements) |
/// | `append()`, `appendChild()` | [push()](HtmlFragment::push), [add_child()](ElementData::add_child), `extend()` |
/// | `prepend()`, `insertBefore()` | [child_nodes_mut()](HtmlFragment::child_nodes_mut)`.insert(index, node)` |
/// | `removeChild()` | `child_nodes_mut().remove(index)` or `.retain(…)` |
/// | `replaceChildren()` | `*child_nodes_mut() = nodes` |
/// | `tagName` | [tag_name](ElementData::tag_name) |
/// | `getAttribute()`, `setAttribute()`, `hasAttribute()`, `removeAttribute()` | [get_attribute()](ElementData::get_attribute), [set_attribute()](ElementData::set_attribute), [has_attribute()](ElementData::has_attribute), [remove_attribute()](ElementData::remove_attribute) |
/// | `toggleAttribute()`, `getAttributeNames()` | [toggle_attribute()](ElementData::toggle_attribute), [get_attribute_names()](ElementData::get_attribute_names) |
/// | `id` | [id()](ElementData::id), `None` when missing |
/// | `classList` | [class_list()](ElementData::class_list) to read, [class_list_mut()](ElementData::class_list_mut) to change |
/// | `getElementById()` | [get_element_by_id()](HtmlFragment::get_element_by_id), [get_element_by_id_mut()](HtmlFragment::get_element_by_id_mut) |
/// | `getElementsByTagName()`, `getElementsByClassName()` | [get_elements_by_tag_name()](HtmlFragment::get_elements_by_tag_name), [get_elements_by_class_name()](HtmlFragment::get_elements_by_class_name): iterators, not live lists |
/// | walking the tree (`TreeWalker`, `querySelectorAll("*")`) | [descendants()](HtmlFragment::descendants), and [for_each_descendant_mut()](HtmlFragment::for_each_descendant_mut) to change elements |
/// | `createTextNode()` | [Node::text()], which escapes |
/// | `textContent = text` | [set_text_content()](ElementData::set_text_content) |
/// | `outerHTML`, `innerHTML` | `to_string()`, `element.children.to_string()` |
/// | `innerHTML = html` | `*element.child_nodes_mut() = vec![Node::raw_html(html)]` ([Node::raw_html()]) |
/// | `parentNode`, `nextSibling`, `remove()` | none: nodes don't know their parent, so change the tree from the parent |
///
/// Note that [ElementData::children] is the DOM's `childNodes` (text included), not its
/// `children` (elements only).
///
/// Attribute names are found ignoring ASCII case, as in an HTML document:
/// `get_attribute("id")`, [id()](ElementData::id) and `get_element_by_id` all see
/// `ID="x"`, and the class list reads `Class="a"`. The names are stored and rendered
/// as they're written, so SVG's `viewBox` keeps its capital letter.
///
/// A fragment that is built and dropped is a warning, as with any `#[must_use]` type:
/// `html! { … };` or `footer();` on its own line does nothing. `let _ = …` drops one on
/// purpose.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "a fragment does nothing unless it's rendered or put in another"]
pub struct HtmlFragment(Arc<Vec<Node>>);

/// A node in an [HtmlFragment].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// An element with its attributes and children, like `<p class="x">...</p>`.
    Element(ElementData),
    /// HTML that is written to the output as is: text that has already been escaped,
    /// or markup. Create text nodes with [Node::text], which escapes, and use
    /// [Node::raw_html] to make inserting markup explicit. Like names in
    /// [ElementData], it's a [Cow], so text written in a template is borrowed.
    Text(Cow<'static, str>),
    /// `<!DOCTYPE html>`.
    DocType,
}

impl Node {
    /// A text node, escaped so it's displayed as written: `<` becomes `&lt;`. Like the
    /// DOM's `createTextNode()`. Safe for untrusted input, and the same node that
    /// `{text}` in [html!] creates.
    ///
    /// ```
    /// # use hypersynthetic::Node;
    /// let comment = String::from("<b>hi</b>");
    /// assert_eq!(Node::text(comment).to_string(), "&lt;b&gt;hi&lt;/b&gt;");
    /// ```
    pub fn text(text: impl Into<Cow<'static, str>>) -> Self {
        Node::Text(escape_text(text.into()))
    }

    /// HTML inserted as is, without escaping, like setting the DOM's `innerHTML`.
    /// Never pass untrusted input: it can contain `<script>`. Use [Node::text] for text.
    ///
    /// ```
    /// # use hypersynthetic::Node;
    /// assert_eq!(Node::raw_html("<b>hi</b>").to_string(), "<b>hi</b>");
    /// ```
    pub fn raw_html(html: impl Into<Cow<'static, str>>) -> Self {
        Node::Text(html.into())
    }
}

/// An HTML element: `<tag_name attributes...>children</tag_name>`.
///
/// Names and values are [Cow]s: the ones written in a template are borrowed
/// `&'static str`s, so they aren't copied every time the template runs, and the
/// ones computed at runtime are owned `String`s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementData {
    /// The element's name, like `div` or `my-widget`. If it isn't a valid tag name
    /// (it must start with an ASCII letter and can't contain whitespace, `/`, `>`, `<`,
    /// `=`, quotes or control characters), the element isn't rendered, children
    /// included, since the name could inject markup.
    pub tag_name: Cow<'static, str>,
    /// The attributes, in the order they are rendered.
    pub attributes: Vec<Attribute>,
    /// The nodes between the opening and the closing tag: the DOM's `childNodes`, text
    /// included, not its `children`, which are only the elements. Void elements (`br`,
    /// `img`, `input`, ...) can't have content in HTML, so theirs isn't rendered.
    pub children: HtmlFragment,
    /// Written as `<tag />`. Only void elements are rendered that way (`<br />`, or
    /// `<br>` without it; never with a closing tag). Other elements always get a closing
    /// tag, since browsers ignore `/>` on them.
    pub self_closing: bool,
}

/// An HTML attribute. The value is stored as is, not HTML-escaped: it's escaped when
/// the element is rendered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    /// The attribute's name, rendered as it's written here. A name that isn't valid
    /// HTML is left out when rendering.
    pub name: Cow<'static, str>,
    /// `None` for an attribute without a value, like `disabled`.
    pub value: Option<Cow<'static, str>>,
}

impl Attribute {
    /// Whether this is the attribute called `name`, ignoring ASCII case: a browser
    /// lowercases the names when it reads the HTML, so `ID` and `id` are one
    /// attribute to it. Every method of [ElementData] that looks for an attribute
    /// asks here.
    fn is_named(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }
}

impl HtmlFragment {
    /// A fragment containing `nodes`.
    pub fn new(nodes: Vec<Node>) -> Self {
        HtmlFragment(Arc::new(nodes))
    }

    /// The top-level nodes: the DOM's `childNodes`.
    pub fn child_nodes(&self) -> &[Node] {
        &self.0
    }

    /// The top-level nodes, to change them with `Vec`'s methods: `insert` for the DOM's
    /// `insertBefore()` and `prepend()`, `remove` or `retain` for `removeChild()`, or
    /// assign a new `Vec` for `replaceChildren()`.
    ///
    /// If the nodes are shared with a clone of the fragment, they're copied first, so
    /// the clone doesn't change.
    pub fn child_nodes_mut(&mut self) -> &mut Vec<Node> {
        Arc::make_mut(&mut self.0)
    }

    /// Appends a node at the end.
    pub fn push(&mut self, node: Node) {
        self.child_nodes_mut().push(node);
    }

    /// The number of top-level nodes.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the fragment has no nodes.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A copy of the top-level nodes.
    #[deprecated(
        note = "use `child_nodes()` to read the nodes, `child_nodes().to_vec()` for a copy, \
                or `into_nodes()` if the fragment isn't needed anymore"
    )]
    pub fn get_nodes(&self) -> Vec<Node> {
        self.child_nodes().to_vec()
    }

    /// The top-level nodes, taken out of the fragment. They're copied only if the
    /// fragment shares them with a clone.
    pub fn into_nodes(self) -> Vec<Node> {
        Arc::unwrap_or_clone(self.0)
    }

    /// Iterates over the top-level nodes.
    pub fn iter(&self) -> Iter<'_, Node> {
        self.0.iter()
    }

    /// Iterates over the top-level nodes, mutably.
    pub fn iter_mut(&mut self) -> IterMut<'_, Node> {
        self.child_nodes_mut().iter_mut()
    }

    /// Iterates over the top-level elements, skipping text and doctype nodes. It doesn't
    /// descend into children; use [ElementData::children] for that.
    pub fn iter_elements(&self) -> ElementDataIter<'_> {
        ElementDataIter { iter: self.iter() }
    }

    /// Like [HtmlFragment::iter_elements], but mutable, e.g. to change attributes.
    pub fn iter_elements_mut(&mut self) -> ElementDataIterMut<'_> {
        ElementDataIterMut {
            iter: self.iter_mut(),
        }
    }
}

/// An empty fragment.
impl Default for HtmlFragment {
    fn default() -> Self {
        HtmlFragment::new(Vec::new())
    }
}

impl From<Vec<Node>> for HtmlFragment {
    fn from(nodes: Vec<Node>) -> Self {
        HtmlFragment::new(nodes)
    }
}

impl FromIterator<Node> for HtmlFragment {
    fn from_iter<I: IntoIterator<Item = Node>>(nodes: I) -> Self {
        HtmlFragment::new(nodes.into_iter().collect())
    }
}

/// Concatenates fragments: `items.iter().map(|item| html! { ... }).collect()`.
impl FromIterator<HtmlFragment> for HtmlFragment {
    fn from_iter<I: IntoIterator<Item = HtmlFragment>>(fragments: I) -> Self {
        fragments.into_iter().flatten().collect()
    }
}

impl Extend<Node> for HtmlFragment {
    fn extend<I: IntoIterator<Item = Node>>(&mut self, nodes: I) {
        self.child_nodes_mut().extend(nodes);
    }
}

impl IntoIterator for HtmlFragment {
    type Item = Node;
    type IntoIter = std::vec::IntoIter<Node>;

    fn into_iter(self) -> Self::IntoIter {
        self.into_nodes().into_iter()
    }
}

impl<'a> IntoIterator for &'a HtmlFragment {
    type Item = &'a Node;
    type IntoIter = Iter<'a, Node>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut HtmlFragment {
    type Item = &'a mut Node;
    type IntoIter = IterMut<'a, Node>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl ElementData {
    /// An element without attributes or children. The name can be a `&'static str` or
    /// a `String`.
    pub fn new(tag_name: impl Into<Cow<'static, str>>) -> Self {
        ElementData {
            tag_name: tag_name.into(),
            attributes: Vec::new(),
            children: HtmlFragment::new(Vec::new()),
            self_closing: false,
        }
    }

    /// Appends a node to the children.
    pub fn add_child(&mut self, child: Node) {
        self.children.push(child);
    }

    /// The nodes between the opening and the closing tag: the DOM's `childNodes`. See
    /// [HtmlFragment::child_nodes].
    pub fn child_nodes(&self) -> &[Node] {
        self.children.child_nodes()
    }

    /// The nodes between the opening and the closing tag, to change them. See
    /// [HtmlFragment::child_nodes_mut].
    pub fn child_nodes_mut(&mut self) -> &mut Vec<Node> {
        self.children.child_nodes_mut()
    }

    /// Replaces the children with this text, escaped (see [Node::text]). Like setting
    /// the DOM's `textContent`.
    pub fn set_text_content(&mut self, text: impl Into<Cow<'static, str>>) {
        *self.child_nodes_mut() = vec![Node::text(text)];
    }

    /// Whether the element has an attribute with this name.
    ///
    /// Here and in the other methods that take an attribute's name, the name is
    /// compared ignoring ASCII case, as in an HTML document: `has_attribute("id")`
    /// finds `ID="x"`.
    pub fn has_attribute(&self, name: &str) -> bool {
        self.attributes.iter().any(|attr| attr.is_named(name))
    }

    /// Sets the attribute's value, adding the attribute if it doesn't exist. The value
    /// is escaped when rendered, so pass it unescaped.
    /// Like the DOM's `setAttribute`, an existing attribute keeps its position, and
    /// its name as it was written: `set_attribute("viewbox", …)` changes the value of
    /// `viewBox`, not its spelling.
    /// Duplicates of it are removed, since browsers only use the first one.
    /// The name and the value can be `&'static str`s or `String`s.
    pub fn set_attribute(
        &mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) {
        let name = name.into();
        // Moved into the first matching attribute; still `Some` afterwards if there was none
        let mut value = Some(value.into());
        self.attributes.retain_mut(|attr| {
            if !attr.is_named(&name) {
                return true;
            }
            match value.take() {
                Some(value) => {
                    attr.value = Some(value);
                    true
                }
                None => false,
            }
        });
        if let Some(value) = value {
            self.attributes.push(Attribute {
                name,
                value: Some(value),
            });
        }
    }

    /// Removes all attributes with this name.
    pub fn remove_attribute(&mut self, name: &str) {
        self.attributes.retain(|attr| !attr.is_named(name));
    }

    /// The attribute's value, unescaped. An attribute without a value (`disabled`)
    /// gives an empty string.
    pub fn get_attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|attr| attr.is_named(name))
            .map(|attr| attr.value.as_deref().unwrap_or(""))
    }

    /// The attributes' names, in order and as they're written (`ID` stays `ID`): the
    /// DOM's `getAttributeNames()`.
    pub fn get_attribute_names(&self) -> impl Iterator<Item = &str> {
        self.attributes.iter().map(|attr| &*attr.name)
    }

    /// Adds the attribute (without a value, like `disabled`) if it's missing, and
    /// removes it if it's there; with `force`, only adds (`Some(true)`) or only removes
    /// (`Some(false)`). Returns whether the element has the attribute afterwards. Like
    /// the DOM's `toggleAttribute()`.
    pub fn toggle_attribute(
        &mut self,
        name: impl Into<Cow<'static, str>>,
        force: Option<bool>,
    ) -> bool {
        let name = name.into();
        if self.has_attribute(&name) {
            if force != Some(true) {
                self.remove_attribute(&name);
                return false;
            }
            true
        } else {
            if force != Some(false) {
                self.attributes.push(Attribute { name, value: None });
                return true;
            }
            false
        }
    }

    /// The `id` attribute, if there is one. Like the DOM's `id`, but `None` instead of
    /// an empty string when it's missing. An attribute that is there but empty (`id=""`,
    /// or `id` without a value) gives `Some("")`; `get_element_by_id("")` doesn't find
    /// such an element.
    pub fn id(&self) -> Option<&str> {
        self.get_attribute("id")
    }

    /// The element's classes, to read them: the DOM's `classList`. See [ClassList].
    pub fn class_list(&self) -> ClassList<'_> {
        ClassList::new(self)
    }

    /// The element's classes, to change them: the DOM's `classList`, with `add`,
    /// `remove`, `toggle` and `replace`. See [ClassListMut].
    ///
    /// ```
    /// # use hypersynthetic::ElementData;
    /// let mut button = ElementData::new("button");
    /// button.class_list_mut().add("btn").add("primary");
    /// assert_eq!(button.get_attribute("class"), Some("btn primary"));
    /// ```
    pub fn class_list_mut(&mut self) -> ClassListMut<'_> {
        ClassListMut::new(self)
    }
}

/// The ASCII bytes allowed in tag and attribute names: not controls, whitespace,
/// DEL, `/`, `>`, `<`, `=` or quotes. Bytes 0x80 and above are allowed here: in UTF-8,
/// every byte of a non-ASCII character is 0x80 or above, so it can't be mistaken for
/// one of these. Names are checked for every element on every render, so it's a
/// table built at compile time: one load per byte.
const NAME_BYTES: [bool; 256] = {
    let mut allowed = [true; 256];
    // Controls and whitespace (0x00 to space), then DEL and the characters above
    let mut byte = 0;
    while byte <= b' ' {
        allowed[byte as usize] = false;
        byte += 1;
    }
    let rejected = [0x7f, b'/', b'>', b'<', b'=', b'"', b'\''];
    let mut i = 0;
    while i < rejected.len() {
        allowed[rejected[i] as usize] = false;
        i += 1;
    }
    allowed
};

/// Tag names start with an ASCII letter, and end at whitespace, `/` or `>`. The
/// other characters rejected here (`<`, `=`, quotes, controls) don't end a name, but
/// are never intended and could confuse other parsers.
/// See <https://html.spec.whatwg.org/multipage/parsing.html#tag-name-state>.
///
/// `html!` checks the first letter itself, to make `<_foo>` a compile error and not
/// an element that's silently skipped here: `TagName::parse` in
/// `hypersynthetic_macros/src/parser.rs`. It has to refuse every name written in
/// `html!` that this function refuses, so a change here may need one there.
fn is_valid_tag_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name.bytes().all(|byte| NAME_BYTES[byte as usize])
}

/// Attribute names are one or more characters other than controls, space,
/// `"`, `'`, `>`, `/`, `=` and noncharacters. `<` is also rejected: the parser
/// tolerates it, but it is a parse error and never intended.
/// See <https://html.spec.whatwg.org/multipage/syntax.html#attributes-2>.
///
/// The ASCII rules are the [NAME_BYTES] table. Non-ASCII controls (U+0080 to
/// U+009F) and noncharacters need the characters decoded, which only names
/// with non-ASCII characters pay for.
fn is_valid_attribute_name(name: &str) -> bool {
    let is_noncharacter =
        |c: char| matches!(c, '\u{FDD0}'..='\u{FDEF}') || (c as u32 & 0xFFFE) == 0xFFFE;

    !name.is_empty()
        && name.bytes().all(|byte| NAME_BYTES[byte as usize])
        && (name.is_ascii() || !name.chars().any(|c| c.is_control() || is_noncharacter(c)))
}

/// Elements whose content is code that ends at the first closing tag: `</script`
/// or `</style`, in any case. In a script, `<!--<script` also changes how a browser
/// finds the end.
#[derive(Clone, Copy)]
enum RawText {
    Script,
    Style,
}

impl RawText {
    /// `html!` asks the same question when compiling, to leave the text of these
    /// elements unescaped and to refuse `{value}` in them: `raw_text_language` in
    /// `hypersynthetic_macros/src/parser.rs`. The two have to give the same answer
    /// for every name, so a change here has to be made there too.
    fn of(tag_name: &str) -> Option<RawText> {
        if tag_name.eq_ignore_ascii_case("script") {
            Some(RawText::Script)
        } else if tag_name.eq_ignore_ascii_case("style") {
            Some(RawText::Style)
        } else {
            None
        }
    }

    /// Writes the content guarded. Rendered to a string first, to guard all of it,
    /// elements included.
    ///
    /// Scripts and styles are rare, and this path is kept out of the hot, recursive
    /// `Display` code: inlined there, it made rendering ordinary elements ~15% slower.
    #[cold]
    #[inline(never)]
    fn write_guarded(self, content: &HtmlFragment, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.guard(&content.to_string()))
    }

    /// The content, with the `s` of `<script` and `</script` (or of `</style`)
    /// replaced by the language's escape for it, so it can't end the element early.
    /// The escape means the same in a JavaScript or CSS string, so the code doesn't
    /// change. This is what React does.
    fn guard(self, content: &str) -> Cow<'_, str> {
        // The rest of the name after `s`, the escapes for `s` and `S`, and whether
        // an opening tag counts too
        let (rest, escapes, opening) = match self {
            RawText::Script => ("cript", [r"\u0073", r"\u0053"], true),
            RawText::Style => ("tyle", [r"\73", r"\53"], false),
        };
        let bytes = content.as_bytes();
        let mut guarded = String::new();
        // How much of `content` is already in `guarded`
        let mut copied = 0;
        let mut search_from = 0;
        while let Some(offset) = content[search_from..].find('<') {
            let lt = search_from + offset;
            search_from = lt + 1;
            let closing = bytes.get(lt + 1) == Some(&b'/');
            let s = if closing { lt + 2 } else { lt + 1 };
            let is_tag = (closing || opening)
                && bytes
                    .get(s)
                    .is_some_and(|byte| byte.eq_ignore_ascii_case(&b's'))
                && bytes
                    .get(s + 1..s + 1 + rest.len())
                    .is_some_and(|name| name.eq_ignore_ascii_case(rest.as_bytes()));
            if is_tag {
                guarded.push_str(&content[copied..s]);
                guarded.push_str(escapes[usize::from(bytes[s] == b'S')]);
                copied = s + 1;
            }
        }
        if copied == 0 {
            return Cow::Borrowed(content);
        }
        guarded.push_str(&content[copied..]);
        Cow::Owned(guarded)
    }
}

/// Elements that can't have children, so they have no end tag.
/// See <https://html.spec.whatwg.org/multipage/syntax.html#void-elements>.
///
/// This list has a copy. `html!` has the same one, to know that these elements end
/// with their tag: `is_void_element` in `hypersynthetic_macros/src/parser.rs`. A
/// proc-macro crate and the crate that uses it can't share a function, so a change
/// here has to be made there too.
fn is_void_element(tag_name: &str) -> bool {
    const VOID_ELEMENTS: [&str; 13] = [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source",
        "track", "wbr",
    ];
    VOID_ELEMENTS
        .iter()
        .any(|void| void.eq_ignore_ascii_case(tag_name))
}

/// Attributes that are on whenever they're present, whatever their value: a `bool`
/// value decides whether they're rendered.
/// See <https://html.spec.whatwg.org/multipage/indices.html#attributes-3>.
pub(crate) fn is_boolean_attribute(name: &str) -> bool {
    const BOOLEAN_ATTRIBUTES: [&str; 28] = [
        "allowfullscreen",
        "async",
        "autofocus",
        "autoplay",
        "checked",
        "controls",
        "default",
        "defer",
        "disabled",
        "formnovalidate",
        "hidden",
        "inert",
        "ismap",
        "itemscope",
        "loop",
        "multiple",
        "muted",
        "nomodule",
        "novalidate",
        "open",
        "playsinline",
        "readonly",
        "required",
        "reversed",
        "selected",
        "shadowrootclonable",
        "shadowrootdelegatesfocus",
        "shadowrootserializable",
    ];
    BOOLEAN_ATTRIBUTES
        .iter()
        .any(|boolean| boolean.eq_ignore_ascii_case(name))
}

/// Iterator returned by [HtmlFragment::iter_elements].
pub struct ElementDataIter<'a> {
    iter: Iter<'a, Node>,
}

impl<'a> Iterator for ElementDataIter<'a> {
    type Item = &'a ElementData;

    fn next(&mut self) -> Option<Self::Item> {
        for node in self.iter.by_ref() {
            if let Node::Element(element_data) = node {
                return Some(element_data);
            }
        }
        None
    }
}

/// Iterator returned by [HtmlFragment::iter_elements_mut].
pub struct ElementDataIterMut<'a> {
    iter: IterMut<'a, Node>,
}

impl<'a> Iterator for ElementDataIterMut<'a> {
    type Item = &'a mut ElementData;

    fn next(&mut self) -> Option<Self::Item> {
        for node in self.iter.by_ref() {
            if let Node::Element(element_data) = node {
                return Some(element_data);
            }
        }
        None
    }
}

// Rendering writes straight into the formatter, passing it down to the children,
// so the output is built in one buffer instead of a String per nesting level.

impl fmt::Display for ElementData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A name from user data (`ElementData::new(name)`) that isn't valid HTML
        // could inject markup, and an element can't be rendered without its name,
        // so the whole element is skipped, like an invalid attribute.
        if !is_valid_tag_name(&self.tag_name) {
            return Ok(());
        }
        write!(f, "<{}", self.tag_name)?;
        // Names can come from user data (`<div {name}="v">`). A name that isn't
        // valid HTML could close the tag or start a new attribute, and can't be
        // rendered safely, so it is skipped.
        for attr in &self.attributes {
            if !is_valid_attribute_name(&attr.name) {
                continue;
            }
            match &attr.value {
                Some(value) => {
                    write!(f, " {}=\"{}\"", attr.name, escape_attribute(value.as_ref()))?
                }
                None => write!(f, " {}", attr.name)?,
            }
        }

        // A void element ends here: it can't have content, and an end tag is an
        // error that browsers ignore, except `</br>`, which they read as another
        // `<br>`. `/>` is only meaningful on void elements: browsers ignore it on
        // other tags and treat `<div />` as an unclosed `<div>`.
        if is_void_element(&self.tag_name) {
            return f.write_str(if self.self_closing { " />" } else { ">" });
        }

        f.write_str(">")?;
        match RawText::of(&self.tag_name) {
            Some(raw_text) => raw_text.write_guarded(&self.children, f)?,
            None => fmt::Display::fmt(&self.children, f)?,
        }
        write!(f, "</{}>", self.tag_name)
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Node::Text(text) => f.write_str(text),
            Node::Element(element_data) => fmt::Display::fmt(element_data, f),
            Node::DocType => f.write_str("<!DOCTYPE html>"),
        }
    }
}

impl fmt::Display for HtmlFragment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|node| fmt::Display::fmt(node, f))
    }
}

#[cfg(feature = "rocket")]
impl<'r> rocket::response::Responder<'r, 'static> for HtmlFragment {
    fn respond_to(
        self,
        req: &'r rocket::request::Request<'_>,
    ) -> rocket::response::Result<'static> {
        rocket::response::content::RawHtml(self.to_string()).respond_to(req)
    }
}

#[cfg(feature = "axum")]
impl axum::response::IntoResponse for HtmlFragment {
    fn into_response(self) -> axum::response::Response {
        axum::response::Html(self.to_string()).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_serializes() {
        let mut body = ElementData::new("body".to_string());

        let text = Node::Text("Hello, Rust!".into());
        body.add_child(text);

        let mut div = ElementData::new("div".to_string());
        div.set_attribute("class".to_string(), "container".to_string());

        let inner_text = Node::Text("This is inside a div.".into());
        div.add_child(inner_text);

        body.add_child(Node::Element(div));

        let document = Node::Element(body);

        assert_eq!(
            document.to_string(),
            "<body>Hello, Rust!<div class=\"container\">This is inside a div.</div></body>"
        )
    }
}
