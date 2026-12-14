use crate::components::{background_blur, heading_2, heading_3};
use leptos::html::{a, p};
use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    background_blur().child((
        heading_2().child("About"),
        p().child("What Time makes it easy to compare the local time in cities around the world. See what time it is elsewhere, compare time zones and find overlapping working hours to help plan meetings."),
        heading_3().child("Data sources"),
        p().child((
            "Time zone information is based on the ",
            a().class("text-info underline").attr("href", "https://www.iana.org/time-zones").child("IANA Time Zone Database"),
            ". The list of cities and their geographical information comes from ",
            a().class("text-info underline").attr("href", "https://www.geonames.org/").child("GeoNames"),
            ". The map was sourced from ", a().attr("href", "https://www.amcharts.com/svg-maps/time-zone-areas/").child("amCharts"),
            ". Many thanks to all three projects for making their data freely available."
        )),
        heading_3().child("Privacy"),
        p().child("All time zone calculations happen directly in your browser. The website does not send your selected cities or time zone calculations to a server."),
        p().child("The website uses Google Analytics to understand how it is used, including the number of visits and the approximate geographical distribution of visitors. Google Analytics may use cookies and collect technical information about your browser and device."),
        p().child("No account or personal details are required to use the website."),
    ))
}
