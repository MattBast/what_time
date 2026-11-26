use leptos::attr::custom::CustomAttr;
use leptos::html::{div, Div, HtmlElement};
use leptos::prelude::*;

/// Add a solid colour blur behind an element.
/// Use it like this
/// ```html
/// <BackgroundBlur>
///    <Child/>
/// </BackgroundBlur>
/// ```
#[component]
pub fn BackgroundBlur(children: Children) -> impl IntoView {
    div()
        .attr("class", "bg-radial from-base-100 from-20%")
        .child(children())
}

/// Add a solid colour blur behind an element.
/// Use it like this
/// ```rust
/// use what_time::components::background_blur;
/// use leptos::html::div;
/// use leptos::prelude::*;
///
/// background_blur().child(div());
/// ```
pub fn background_blur() -> HtmlElement<Div, (CustomAttr<String, String>,), ()> {
    div().attr("class".into(), "bg-radial from-base-100 from-20%".into())
}
