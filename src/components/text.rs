use leptos::attr::{Attr, Id};
use leptos::html::{div, h1, li, Div, HtmlElement, Li, H1};
use leptos::prelude::*;
use leptos::tachys::html::class::Class;

pub fn intro_text() -> HtmlElement<Div, (Class<String>,), ()> {
    div().class("w-full".into())
}

pub fn intro_title() -> HtmlElement<H1, (Attr<Id, String>, Class<String>), ()> {
    h1().id("main-heading".into()).class(
        "text-5xl text-center font-bold tracking-tight text-base-content leading-none sm:text-6xl"
            .into(),
    )
}

pub fn intro_subtitle() -> HtmlElement<Div, (Class<String>,), ()> {
    div().class("text-base text-center text-base-content leading-normal mt-8".into())
}

pub fn inline_li() -> HtmlElement<Li, (Class<String>,), ()> {
    li().class("block px-4 sm:inline-block mb-2".into())
}

pub fn heading_2() -> HtmlElement<H1, (Attr<Id, String>, Class<String>), ()> {
    h1().id("heading-2".into())
        .class("text-3xl font-bold tracking-tight text-base-content leading-none mt-8 mb-2".into())
}

pub fn heading_3() -> HtmlElement<H1, (Attr<Id, String>, Class<String>), ()> {
    h1().id("heading-3".into())
        .class("text-xl font-bold tracking-tight text-base-content leading-none mt-8 mb-2".into())
}
