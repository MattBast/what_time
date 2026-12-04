// modules
pub mod components;
pub mod get_hours;
pub mod pages;
pub mod timezone;
pub mod url_parse;

// crates
use crate::pages::*;
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::path;

/// The city parameters in the URL.
const CITIES: &str = "cities";

/// Defines the name of the "current_time" url parameter
pub const CURRENT_TIME: &str = "current_time";

/// Defines the name of the "hours" url parameter which defines
/// how many hours are presented on the page.
pub const HOURS: &str = "hours";

/// Defines if the app drawer is open or closed.
pub const DRAWER: &str = "drawer";

/// Document title shown in the browser tab and search results.
const APP_TITLE: &str = "What Time - Compare timezones, fast";

/// Short summary for search engines (`<meta name="description">`).
const META_DESCRIPTION: &str =
    "What Time makes it easy to compare the local time in cities around the world. See what time it is elsewhere, compare time zones and find overlapping working hours to help plan meetings.";

/// Production URL for Open Graph link previews (`og:url`).
const SITE_URL: &str = "https://mattbast.github.io/what_time/";

/// Absolute URL for social preview images (`og:image`, `twitter:image`).
const OG_IMAGE_URL: &str = "https://mattbast.github.io/what_time/og-image.png";

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text=APP_TITLE/>
        <Meta name="description" content=META_DESCRIPTION/>
        <Meta name="viewport" content="width=device-width, initial-scale=1.0" />

        <Meta property="og:title" content=APP_TITLE/>
        <Meta property="og:description" content=META_DESCRIPTION/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:url" content=SITE_URL/>
        <Meta property="og:image" content=OG_IMAGE_URL/>
        <Meta property="og:image:width" content="1200"/>
        <Meta property="og:image:height" content="630"/>

        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:title" content=APP_TITLE/>
        <Meta name="twitter:description" content=META_DESCRIPTION/>
        <Meta name="twitter:image" content=OG_IMAGE_URL/>

        <Router>
            <main>
                <Routes fallback=|| "Page not found.">
                    <ParentRoute path=path!("") view=Wrapper>
                        <Route path=path!("/") view=Home/>
                        <Route path=path!("/what_time") view=Home/> // <-- Needed for GitHub pages which uses the base path `/what_time`
                        <Route path=path!("/compare/*cities") view=Home/>
                        <Route path=path!("/what_time/compare/*cities") view=Home/>
                        <Route path=path!("/about") view=About/>
                        <Route path=path!("/what_time/about") view=About/>
                    </ParentRoute>
                </Routes>
            </main>
        </Router>
    }
}
