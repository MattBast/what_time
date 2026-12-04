use crate::components::{logo, theme_toggle};
use leptos::html::{a, div};
use leptos::prelude::*;
use leptos_router::components::Outlet;

#[component]
pub fn Wrapper() -> impl IntoView {
    div()
        .attr(
            "class",
            concat!(
                // Layout
                "flex flex-col justify-center min-h-screen ",
                "px-4 sm:px-8 lg:px-12 ",
                // Base background
                "bg-base-100 ",
                // Dot pattern
                "bg-size-[16px_16px] ",
                "bg-[radial-gradient(var(--color-base-300)_1px,transparent_1px)]"
            ),
        )
        .child((header(), div().attr("class", "my-16").child(Outlet())))
}

fn header() -> impl IntoView {
    div()
        .attr("class", "fixed top-0 left-0 right-0 z-50 bg-base-100")
        .child(
            div().attr("class", "mx-auto max-w-7xl p-4 sm:p-8").child(
                div()
                    .attr("class", "flex items-center justify-between")
                    .child((
                        div().class("flex gap-4 items-center").child((
                            logo(),
                            a().attr("href", "/compare").child("Compare"),
                            a().attr("href", "/about").child("About"),
                        )),
                        theme_toggle(),
                    )),
            ),
        )
}
