#![deny(unused_must_use)]

use hypersynthetic::prelude::*;

#[component]
fn Card(title: &str) -> HtmlFragment {
    html! { <div>{title}</div> }
}

fn footer() -> HtmlFragment {
    html! { <footer>"Bye"</footer> }
}

fn main() {
    // Built and thrown away: the `;` ends the statement
    html! { <p>"Hello"</p> };
    footer();
    html! { <Card title="Hi" /> };
    // Taking the result on purpose is fine
    let _ = footer();
}
