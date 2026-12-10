# Changelog

Changes to `hypersynthetic` and `hypersynthetic_macros`, which are released together.

## Unreleased

### Changed

- Requires Rust 1.88 or newer (was 1.85): the fix below needs the positions of tokens,
  which the compiler gives to macros since 1.88.
- A tag name ends where HTML ends it, and can have dots:
  - `<x-a.b>` and `<x-1.5.2>` are the elements `x-a.b` and `x-1.5.2`. They used to be
    `x-a` with an attribute `.b`, and `x-1.5` with an attribute `.2`, with no error.
  - Whitespace before `-` or `.` ends the name: `<x -b>` is the element `x` with the
    attribute `-b`, where it used to be the element `x-b`, and `<My -b>` is the
    component `My`. Whitespace after a `-` still doesn't: `<x- a>` is `x-a`.
- A closing tag of a void element is a compile error in `html!`: `<br></br>`,
  `<input></input>`. It's an error in HTML too, and browsers read `</br>` as a second
  `<br>`. In 0.10 it compiled and was rendered as written. Write `<br>` or `<br />`.
- `{value}` in `html!` inserts everything that is HTML as HTML: a `Node` and an
  `ElementData` too, and any of them or an `HtmlFragment` behind `&&`, `&mut`, `Box`,
  `Rc`, `Arc`, `Cow` or `Option`. Only `HtmlFragment`, `&HtmlFragment` and their
  `Option`s were; the rest was formatted and escaped, so the markup showed up as text
  (`&lt;p&gt;...`). That includes what `get_element_by_id` and iterating over a
  fragment give. To show markup as text, write `{value.to_string()}`.
- An attribute written twice on an element is a compile error in `html!`:
  `<div class="a" class="b">` is "duplicate attribute `class`: browsers use the first
  one and ignore the rest". It's an error in HTML too, one that browsers pass over in
  silence, so the second attribute never did anything. In 0.10 both were rendered.
  Names are compared ignoring ASCII case, as browsers do: `ID` and `id` are duplicates.
  Write one attribute with the whole value: `class="a {extra}"`. Names that are only
  known at runtime (`{name}="value"`) aren't checked.
- The compiler and clippy treat a component as the function it's written as, where
  they used to see mostly generated code and skip it. This can bring new warnings:
  - A component that nothing uses is "function `Card` is never used", at its name. It
    used to be "fields `title` and `count` are never read" if it had props, and no
    warning at all if it had none.
  - `#[must_use]` on a component now goes on the function that `html!` calls. A
    component doesn't need one (see `HtmlFragment` below), and a bare `#[must_use]` on
    it gets clippy's `double_must_use`.
  - In rustdoc a component's signature reads `fn Card(_: CardProps)`, where it was
    `fn Card(props: CardProps)`.
- `HtmlFragment` is `#[must_use]`: a fragment that is built and dropped is a warning,
  "unused `HtmlFragment` that must be used". That's `html! { … };` or `footer();` on a
  line of its own, where the markup goes nowhere. `let _ = …` drops one on purpose.
  With clippy's `pedantic` group, a public component or function that returns a
  fragment no longer gets `must_use_candidate`. A bare `#[must_use]` written on one
  for that lint is now clippy's `double_must_use`, on by default: remove it, or give
  it a reason (`#[must_use = "…"]`).

### Added

- Void elements (`br`, `img`, `input`, ...) can be written as in HTML, without the `/`:
  `<p>"one"<br>"two"</p>`, `<input type="text">`. They're rendered the way they're
  written, so `<br />` still renders `<br />`. `<br>` used to fail with "unclosed `<br>`"
  or "expected closing tag `br`, found `p`".
- A closing tag is matched to its opening tag ignoring ASCII case, as in HTML:
  `<div>...</dIV>` and `<foreignObject>...</foreignobject>` compile. They used to fail
  with "expected closing tag `div`, found `dIV`". The element is rendered with the name
  in its opening tag. Component names are still matched exactly, and a name that starts
  with an uppercase letter is still a component, so `<div>...</DIV>` is an error, which
  now says why.
- A custom element's name can start with an uppercase letter, as in HTML: `<My-widget>`
  is the element `my-widget`, and `</My-widget>` closes `<my-widget>`. A component's
  name can't have a hyphen, so there's nothing else it could be. They used to fail with
  "invalid prop name `-widget`" and "expected closing tag `my-widget`, found `My`".
- A part of a custom element's name after a hyphen can start with a digit, as in HTML:
  `<x-1>`, `<my-1st-widget>`. They used to fail with "expected ident".
- A string in the template sets a `&str` prop and a `String` prop alike:
  `<Card title="Hello {name}" />` works with `title: &str`, and `<Card title="Hello" />`
  with `title: String`. They used to fail with "expected `&str`, found `String`" and
  "expected `String`, found `&str`": a string with `{...}` in it was always a `String`,
  and one without always a `&str`. Setters that take other types get the string as
  before. The price is compile time: about 1 ms for every string prop in a template.
- Component props can be named after Rust keywords: with a parameter `r#type: &str`,
  `<Field type="email" />` sets it. It used to fail with "expected identifier, found
  keyword `type`".
- A component can have a generic parameter that no prop's type says:
  `fn Zero<T: Default + Display>()`, `fn Stars<const N: usize>()`, or `T` in
  `fn Sample<T: Iterator>(item: T::Item)`. The tag gives it, as a function call would:
  `<Zero::<u32> />`, `<Stars::<3> />`. Such a component used to fail where it's
  defined, with "type parameter `T` is never used" or "type annotations needed". A tag
  could have type arguments before (`<Shows::<u64> value={5} />`), which is now tested
  and documented.
- A closing tag can leave a component's type arguments out:
  `<Frame::<u8> label={1}>...</Frame>`. It used to fail with "expected closing tag
  `Frame::<u8>`, found `Frame`". Repeating them (`</Frame::<u8>>`) still works, and
  different ones are still an error.
- A component's type arguments can be written without the `::` in a tag:
  `<Zero<u32> />` is `<Zero::<u32> />`. It used to fail with "comparison operators
  cannot be chained".

### Fixed

- `html!` compiles in a crate with `#![forbid(unused_imports)]`. A `{value}`, an
  `attr={value}` or a string prop in a template was error E0453, "allow(unused_imports)
  incompatible with previous forbid": the generated code allowed the lint, which a
  `forbid` doesn't let anything do.
- An attribute without a value swallowed the next one if its name started with `:`, `@`
  or `.`: `<button disabled :if={show}>` rendered `<button disabled:if="false">`,
  ignoring the condition, and `<button disabled @click="go()">` rendered
  `disabled@click="go()"`. Whitespace before `:`, `@`, `.` or `-` now ends an attribute
  name, as in HTML.
  One consequence: `<div data - test="1">` is now the two attributes `data` and
  `-test`, where it used to be `data-test`.
- Void elements never get a closing tag when rendered: `ElementData::new("br")` rendered
  `<br></br>`, which browsers show as two line breaks, and now renders `<br>`. Children
  added to a void element aren't rendered.
- A hyphenated name after a path, as in `<ui::My-widget>`, is "`ui::My-widget` isn't a
  valid tag name: element names can't be paths, and component names can't have a
  hyphen". It used to be "invalid prop name `-widget`", or with a lowercase name
  "`ui::my` isn't a valid tag name", about half of it.
- A void element's name written as a component's, like `<BR>`, says what it is where
  it's left unclosed: "expected closing tag `BR`, found `p`. `BR` starts with an
  uppercase letter, which makes it a component, and a component needs a closing tag.
  For the void element, write `<br>`".
- A closing tag with nothing to close, as in `<p>"text"</p></div>`, says so: "unexpected
  closing tag `</div>`: no `<div>` is open here". It used to be "expected ident".
- `disabled={Some(false)}` rendered `disabled="false"`, which disables: on boolean
  attributes only a plain `bool` or `&bool` decided whether the attribute is there.
  An `Option<bool>` does now (`None` and `Some(false)` leave it out, `Some(true)`
  renders `disabled`), and so does a `bool` behind `&&`, `&mut`, `Box`, `Rc`, `Arc` or
  `Cow`. On other attributes nothing changes: `aria-expanded={Some(false)}` is still
  `aria-expanded="false"`.
- `<script>` and `<style>` written in mixed case (`<sCRIPT>`) were treated as ordinary
  elements by `html!`, though browsers run them as scripts and styles: their text was
  HTML-escaped, which breaks the code (`a &lt; b`), and `{value}` was accepted and
  HTML-escaped, which doesn't make a value safe inside JavaScript. They now get the
  same treatment as `<script>` and `<style>`: text as written, `{value}` a compile
  error.
- An element name that doesn't start with an ASCII letter, like `<_foo>` or `<über>`, is
  a compile error in `html!`. It used to compile and render nothing, without its
  content: such a name isn't a tag in HTML, so the renderer skipped the element.
- A compile error instead of a panic ("proc macro panicked") for a component prop whose
  name starts with a digit: `<Card 5="x" />`.
- `#[component]` on an `async fn`, `unsafe fn`, `const fn` or `extern fn` is an error
  that says so, at the keyword: "a component can't be an `async fn`, because `html!`
  calls it without `.await`: await what it needs before `html!` and pass the result as
  a prop". `async` used to fail with "expected `HtmlFragment`, found future" and `unsafe`
  with "call to unsafe function `__Card`", both pointing at `#[component]`. An
  `extern "C" fn` compiled, and so did a `const fn` whose body was const, with the
  keyword doing nothing for the component.
- A component prop can be named `build`. It used to fail with "duplicate definitions
  with name `build`": the props builder has a method for every prop, and its final
  method had that name. `html!` now ends the builder with a method called `__hs_build`,
  which is the one name a prop can't have (a clear error says so). Code that builds a
  props struct by hand, which isn't a supported use, has to call that instead of
  `build()`.
- `#[component]` on a method (a function with a `self` parameter) is one error: "a
  component can't take `self`, because it's a function and not a method: move it out
  of the `impl` block and pass what it needs from `self` as a prop". It used to be five
  errors about generated code, starting with "struct is not supported in `trait`s or
  `impl`s". A component in an `impl` block without `self` still gets those: the macro
  can't see where a function is.
- A component that returns something other than an `HtmlFragment` gets its
  "mismatched types" error at the return type (`-> String`), where it used to underline
  `#[component]`. A component without a return type is "a component has to return an
  `HtmlFragment`: add `-> HtmlFragment`", at its name.
- A component declared to return a `Result` or an `Option` gets an error that says what
  to do instead: "a component can't return a `Result`, because `html!` has nowhere to
  pass an error on to: do what can fail before `html!` and pass the result as a prop,
  or return a fragment that shows the error". The compiler's own error came with a
  suggestion to add `.expect("REASON")`.
- A component path starting with `::` (`<::my_crate::Card>`) only worked at the top
  level of `html!` and self-closed. It now works inside other elements and with a
  closing tag.
- `html!` no longer breaks where `Some`, `None` or `format!` mean something else, for
  example after `use Filter::*;` for an enum with a `None` variant.
- A value passed to a component as `&mut Vec<&str>`, `&mut Ctx<'_>` or a similar type
  stayed mutably borrowed after the component returned, so it couldn't be used again:
  `#[component]` gave all elided lifetimes of the parameters one shared lifetime. Each
  now gets its own, as in an ordinary function. A component body that only compiled
  because the lifetimes were tied together (`list.push(item)` with `list: &mut Vec<&str>`
  and `item: &str`) now needs them named explicitly, as it would without `#[component]`.
- `#[component]` failed with "lifetime name `'a` shadows a lifetime name that is already
  in scope" on a function with a reference parameter (`text: &str`) that also wrote
  `for<'a>` somewhere: in a parameter type like `Box<dyn for<'a> Fn(&'a str) -> &'a str>`,
  in a bound, or in the body. The lifetimes that `#[component]` declares now avoid every
  lifetime name the function uses. For the same reason, a body that uses a lifetime
  nobody declared no longer compiles by accident.
- The methods of `ElementData` that take an attribute's name find it ignoring ASCII
  case, as browsers do: `get_attribute`, `has_attribute`, `set_attribute`,
  `remove_attribute`, `toggle_attribute`, and what's built on them (`id()`, the class
  list, `get_element_by_id`, `get_elements_by_class_name`). Before, `<div ID="x">`
  wasn't found by `get_element_by_id("x")`, and `class_list_mut().add("b")` on
  `<div Class="a">` added a second `class` attribute, which browsers ignore.
  Names are still stored and rendered as written: `set_attribute("viewbox", …)` changes
  the value of an existing `viewBox` and leaves its spelling.
- `get_element_by_id("")` and `get_element_by_id_mut("")` find nothing, like the DOM's
  `getElementById("")`. They used to give the first element with an empty `id`
  (`<div id="">`, `<div id>`, or `id={slug}` with an empty `slug`), so a lookup with an
  id that happened to be empty could return, and change, an unrelated element.
  `id()` still gives `Some("")` for such an element.
- A prop written as a raw identifier, `<Field r#type="email" />`, is still an error, but
  the error now says what to write: "write `type`. The `r#` is only for Rust code, and
  `html!` doesn't need it". It used to suggest `r_type`, a prop that doesn't exist.
- A prop given twice, `<Card title="a" title="b" />`, says so: "prop `title` is given
  twice: a prop takes one value, so remove one of them", at the second one. It used to
  be a type error at the second value ("expected
  `CardPropsBuilder_Error_Repeated_field_title`, found `&str`") and a deprecation
  warning.
- Errors about an attribute, prop or tag name underline the whole name. For a name of
  more than one token they underlined the first: `data` in `data-x`, only the `@` in
  `@click`, `my` in `</my-widget>`, and `ui` in `</ui::Frame>`.
- A lint attribute on a component covers everything `#[component]` makes of it.
  `#[allow(dead_code)]` did nothing for a component that isn't used, and
  `#[expect(dead_code)]` added a second warning, "this lint expectation is unfulfilled":
  the attribute stayed on the function, and the warning was about the props struct.
  Lint levels now go on the function that has the component's name, with the function
  as written inside it, and what the component allows is allowed for its props struct.
  `#[allow(non_snake_case)]` silences one more of the three warnings for a prop like
  `Title`; the other two are about the generated setter, which no attribute reaches.
- The `single_use_lifetimes` lint (off by default) isn't reported for a lifetime
  parameter that the component needs, like `'x` in
  `fn Pair<'x>(first: &'x str, second: &'x str)`: it was about the generated function,
  which uses it once.
- A missing prop, as in `<Job title="x" />` for `fn Job(title: &str, count: u32)`, is
  reported at the component's name, `Job`, where it underlined the whole `html! { … }`.
  The two warnings that come with it are there too. The message is still
  typed-builder's: "this method takes 1 argument but 0 arguments were supplied", with
  the prop's name in "argument #1 of type
  `JobPropsBuilder_Error_Missing_required_field_count` is missing".
- With clippy's `pedantic` group, a component that only shows its `children` got
  `needless_pass_by_value`, "consider taking a reference instead", and following that
  broke the component, since the content between the tags is passed as an
  `HtmlFragment`. It isn't reported for `children` any more. Other props still can
  be, where the advice works (`items: Vec<String>` that is only read). With the
  `restriction` lint `shadow_same` on, such a component gets "`children` is shadowed
  by itself" instead.
- `</BR>` after a `<br>` gets the error that `</br>` gets: "`<br>` is a void element,
  so it has no closing tag: remove `</BR>`". It used to be "expected closing tag `p`,
  found `BR`", about the tag around it. A component named `Br` still closes with `</Br>`.

## 0.10.0 (2026-10-10)

A large release: safer output, much faster building of pages that use components with
children, a DOM-like API for changing HTML after it's built, and many fixes to `html!`
and `#[component]`.

### Breaking changes

They come in two kinds: changes the compiler will point out when you upgrade, and
changes that compile as before but render different HTML. Read the second list
carefully.

#### The compiler will point these out

- Requires Rust 1.85 or newer (now declared as `rust-version`).
- **The content between a component's tags goes to the parameter named `children`.**
  In 0.9 it went to the first parameter of type `HtmlFragment`, whatever its name. Now
  `children` can be anywhere in the parameter list, and other `HtmlFragment` parameters
  are ordinary props, so a component can take several pieces of HTML. Rename your slot
  parameters:

  ```rust
  // 0.9
  #[component]
  fn Card(inner_block: HtmlFragment, title: &str) -> HtmlFragment { ... }

  // 0.10
  #[component]
  fn Card(children: HtmlFragment, title: &str) -> HtmlFragment { ... }
  ```

  `children` is optional (an empty fragment when no content is given), can be passed
  as an attribute (`<Card children={fragment} />`), and must be an `HtmlFragment`. If a
  component accepts children but doesn't use them, keep the name and add
  `#[allow(unused_variables)]` to the parameter: `_children` is rejected, since it
  wouldn't receive the content.
- Removed from the public API: the `ComponentWithSlots` and `PropsOrNoPropsBuilder`
  traits, and the `component_with_slots_view` and `component_with_slots_props_builder`
  functions. `component_view` and `component_props_builder` are no longer in the prelude
  and are hidden from the docs: they're only for code that `html!` generates.
- `typed_builder` and `typed_builder_macro` are no longer re-exported (at the crate root
  or in the prelude), so typed-builder's version isn't part of hypersynthetic's API.
  `#[builder(...)]` attributes on component parameters keep working without it; code
  that used `hypersynthetic::typed_builder` directly needs its own dependency.
- Inside `<script>` and `<style>`, `{value}` (also inside a string literal) is a compile
  error: HTML escaping can't make a value safe in JavaScript or CSS. Insert values with
  `{{value}}`, after making sure they're safe as code (e.g. JSON-encoded). Elements and
  components inside `<script>`/`<style>` are compile errors too.
- A lowercase path as a tag name (`<foo::bar>`) is a compile error; 0.9 rendered
  `<bar>`.
- `HtmlFragment` is a struct with a private field instead of the enum
  `HtmlFragment::Nodes(Vec<Node>)`. Build fragments with `HtmlFragment::new`,
  `From<Vec<Node>>` or `collect()`, and read them with `child_nodes()`, `iter()`,
  `into_nodes()`, ...
- Names, values and text are `Cow<'static, str>` instead of `String`: text written in a
  template is borrowed rather than copied on every render.
  - `ElementData::tag_name`, `Attribute::name`, `Attribute::value` (an
    `Option<Cow<'static, str>>`), and `Node::Text`.
  - `ElementData::new` and `set_attribute` accept `&'static str` or `String`, so most
    calls still compile.
  - Build text nodes with `Node::text(...)` (escapes) or `Node::raw_html(...)` (as is);
    `Node::Text(s.into())` also works. Read a `Cow` as a `String` with `.into_owned()`,
    or as a `&str` with `&*`.
- `ElementData::get_attribute` returns `Option<&str>` (was `Option<String>`), and an
  attribute without a value gives `Some("")`.

#### Compiles as before, renders differently

- `{fragment}` inserts an `HtmlFragment` as HTML. In 0.9 it was formatted and escaped,
  so the markup showed up as text; `{{fragment}}` produced a single raw text node and
  now inserts the nodes too.
- A `bool` value on an HTML boolean attribute (`disabled`, `checked`, `selected`,
  `hidden`, `required`, ... 28 in all, per the HTML spec) decides whether the attribute
  is there: `disabled={false}` leaves it out, `disabled={true}` renders `disabled`. In
  0.9 it rendered `disabled="false"`, which still disabled the element. On other
  attributes a `bool` is still `"true"`/`"false"` (`aria-expanded`, `hx-boost`).
- String literals inside `<script>` and `<style>` are no longer HTML-escaped (`a > b` in
  CSS and `&&` in JavaScript were broken).
- Inside `<script>` and `<style>`, rendering escapes sequences that would end the
  element early: the `s` of `<script`/`</script` becomes `\u0073` (or `\u0053`), and
  the `s` of `</style` becomes `\73` (or `\53`), as React does. These mean the same in
  JavaScript and CSS strings, so `{{value}}` in a script can't close it.
- `<div />` and other self-closing non-void elements render as `<div></div>`. Browsers
  ignore `/>` on them, so 0.9's output opened an element that swallowed its following
  siblings. Void elements (`<br />`, `<img />`, ...) are unchanged.
- An attribute whose name isn't valid HTML (empty, or containing whitespace, quotes,
  `>`, `/`, `=`, `<` or control characters) is left out when rendering, and an element
  whose tag name isn't valid is left out with its children. Dynamic attribute names
  (`<div {name}="v">`) were escaped in 0.9, which didn't prevent injecting attributes.
- `{{` and `}}` are literal braces in attribute values, as in text and `format!`: write
  `x-data="{{ open: false }}"` for `x-data="{ open: false }"`.
- Attribute values are stored unescaped and escaped when rendering. Values passed to
  `set_attribute` are now escaped, so don't escape them beforehand, and `get_attribute`
  returns the value as written (0.9 returned `&amp;` for values from `html!`).
- `set_attribute` replaces an existing attribute, keeping its position and removing
  duplicates of it, like the DOM's `setAttribute()`. In 0.9 it always appended.

### Added

#### `html!`

- `Option` values: `{option}` renders the value inside `Some` and nothing for `None`, and
  `attr={option}` leaves the attribute out for `None`.
- Any expression, with an optional format spec, inside string literals, in text and in
  attribute values: `"{item.name}: {item.price:.2}"`.
- Custom element names with hyphens (`<my-widget>`) and element names that are Rust
  keywords (`<use>` in SVG).
- Alpine.js- and htmx-style attribute names: `@click`, `:class`,
  `x-on:submit.prevent`, `x-on:input.debounce.500ms`, `data-2`.

#### Components

- `#[builder(...)]` on parameters configures the prop: `#[builder(default)]` makes it
  optional, `#[builder(setter(into))]` accepts anything that converts into its type.
- Boolean prop shorthand: `<Button disabled />` is `<Button disabled={true} />`.
- Parameters can use `mut` and other binding modes (`mut items: Vec<String>`).
- Doc comments and `#[deprecated]` on a component apply to the component users call,
  and its `Props` struct gets a doc comment, so components work with
  `#![deny(missing_docs)]`.
- Generic props (`fn List<T: Display>(items: Vec<T>)`) and props with elided lifetimes
  in any form (`&str`, `&'_ T`, `Cow<'_, str>`).

#### A DOM-like API

For changing HTML after it's built, with the DOM's names in snake_case. The docs of
`HtmlFragment` have a table mapping DOM operations to these.

- `child_nodes()` (a slice) and `child_nodes_mut()` (a `Vec`, whose methods cover
  `insertBefore`, `prepend`, `removeChild` and `replaceChildren`), on fragments and
  elements.
- `class_list()` and `class_list_mut()`: the DOM's `classList`, with `contains`, `add`,
  `remove`, `toggle` and `replace` (types `ClassList` and `ClassListMut`).
- `ElementData::toggle_attribute`, `get_attribute_names`, `id` and `set_text_content`.
- Searching, on fragments and elements: `descendants()` (every element below, in tree
  order), `get_element_by_id`, `get_elements_by_tag_name`, `get_elements_by_class_name`,
  and for changing elements, `get_element_by_id_mut` and `for_each_descendant_mut`.
- `Node::text` (escapes, like `createTextNode()`) and `Node::raw_html` (as is).

#### `HtmlFragment`

- Collecting fragments into one: `items.iter().map(|item| html! { ... }).collect()`.
- `PartialEq` and `Eq` (also on `Node`, `ElementData` and `Attribute`), `Default`,
  `From<Vec<Node>>`, `FromIterator<Node>`, `Extend<Node>`, `IntoIterator` (owned, `&`
  and `&mut`), `len`, `is_empty` and `into_nodes`.

### Deprecated

- `HtmlFragment::get_nodes()`, which always copied. Use `child_nodes()` to read the nodes,
  `child_nodes().to_vec()` for a copy, or `into_nodes()` if the fragment isn't needed
  anymore.

### Fixed

- Security: dynamic attribute names could inject attributes
  (`name = "x onmouseover=alert(1)"`), and a `"` in a value passed to `set_attribute`
  could end the attribute. Both are now prevented (see above).
- Variables named like `html!`'s internal ones (`let v = ...; html! { {v} }`) no longer
  conflict with it.
- A local item named `hypersynthetic` no longer breaks `html!` and `#[component]`.
- Literal text between two interpolations was dropped (`"{a}xyz{b}"`).
- `<x crate true false>` rendered one attribute named `cratetruefalse`.
- `#[builder(default)]` failed in crates that don't depend on typed-builder.
- Compile errors instead of panics ("proc macro panicked") for hyphenated prop names
  (`<C data-id="1" />`, with a suggestion), dynamic prop names and `#[component]` on
  something that isn't a function.
- Clearer compile errors: for `<!DOCTYPE html>` typos, unclosed tags (pointing at the
  opening tag), mismatched closing tags (with both names), unexpected tokens among
  children, repeated `:if` or `:for`, `#[component]` with arguments, `impl Trait` props
  (one error suggesting a generic parameter, instead of several about generated code),
  and prop parameters that aren't names.
- The Rocket responder uses `RawHtml`; responses are unchanged.

### Performance

- Rendering writes straight into the output instead of building a string per level:
  3.3× faster for a 100-row table page.
- Fragments are copy-on-write, so inserting one (`{children}` in a layout component)
  shares its nodes instead of deep-copying them at every level of nesting. Building a
  page with three levels of layout components went from 586 µs to 193 µs (with the
  changes below).
- Tag names, attribute names, literal attribute values and literal text from templates
  are borrowed instead of allocated on every render: building pages 15–41% faster,
  depending on the page.
- Tag and attribute names are validated with a byte lookup table.
