use hypersynthetic::prelude::*;

fn main() {
    let name = "Name";
    // Browsers read `</br>` as another `<br>`, and ignore the others
    let _ = html! { <br></br> };
    let _ = html! { <p>"one"<br>"two"</br></p> };
    let _ = html! { <input type="text">{name}</input> };
    let _ = html! { <p><img src="a.png"></img></p> };
    // Like browsers, whatever the case of the name
    let _ = html! { <bR></bR> };
    // Where nothing is open too, and with the first letter uppercase, which would
    // make it a component's name
    let _ = html! { </BR> };
    let _ = html! { <p>"text"</p></Img> };
    // An uppercase first letter makes `<BR>` a component, which needs a closing tag
    let _ = html! { <p><BR></p> };
    let _ = html! { <Hr> };
}
