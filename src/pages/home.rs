use crate::components::{
    background_blur, inline_li, intro_subtitle, intro_text, intro_title, timezone_drawer,
    AddTimezoneButton, AddTimezoneButtonFab, AddTimezoneButtonFabProps,
};
use crate::pages::{Compare, CompareProps, Hours, HoursProps, Map, Overlap, OverlapProps};
use crate::url_parse::{find_city_by_slug, route_cities_slugs, url_query_to_cities};
use crate::{CITIES, DRAWER};
use chrono::{Timelike, Utc};
use leptos::html::{div, title, ul};
use leptos::prelude::*;
use leptos_router::hooks::{query_signal, use_params_map};
use leptos_use_interval_fn::use_interval_fn;

#[component]
pub fn Home() -> impl IntoView {
    let params = use_params_map();

    // Discover which cities are in the URL route
    let timezones_query = Memo::new(move |_| {
        Some(params.with(|params| route_cities_slugs(params.get(CITIES), None)))
    });

    // Start tracking time and check it every minute.
    let (now, set_now) = signal(Utc::now().timestamp());

    // Initially tick once a second to ensure we change when the
    // operating system minute changes.
    let (interval, set_interval) = signal(1000);

    let _ = use_interval_fn(
        move || {
            let now_time = Utc::now();
            set_now.set(now_time.timestamp());

            // Once we reach the first minute, tick once a minute.
            if now_time.second() == 0 {
                set_interval.set(60_000);
            }
        },
        interval,
    );

    let page_title = Memo::new(move |_| {
        params.with(|params| {
            let cities_param = params.get(CITIES).unwrap_or_default();
            let slugs: Vec<&str> = cities_param.split('/').filter(|s| !s.is_empty()).collect();
            route_cities_page_title(&slugs)
        })
    });

    (
        title().attr("text", move || page_title.get()),
        home_content(timezones_query, now),
    )
}

pub fn home_content(
    timezones_query: Memo<Option<String>>,
    time_query: ReadSignal<i64>,
) -> impl IntoView {
    let (drawer_query, set_drawer_query) = query_signal::<bool>(DRAWER);

    timezone_drawer(
        timezones_query,
        set_drawer_query,
        ToChildren::to_children(move || {
            Show(ShowProps {
                when: move || should_show_compare(timezones_query.get()),
                fallback: (|| {
                    div().child((
                        background_blur().child(div().class("pt-24").child(welcome_text())),
                        background_blur().child(
                            div()
                                .class("flex flex-wrap justify-center gap-3 py-8")
                                // Open drawer to add a new city.
                                .child(AddTimezoneButton()),
                        ),
                    ))
                })
                .into(),
                children: ToChildren::to_children(move || {
                    div().child((
                        Compare(CompareProps {
                            cities_query: timezones_query,
                            time_query,
                        }),
                        Hours(HoursProps {
                            cities_query: timezones_query,
                        }),
                        AddTimezoneButtonFab(AddTimezoneButtonFabProps { drawer_query }),
                        Overlap(OverlapProps {
                            cities_query: timezones_query,
                        }),
                        Map(),
                    ))
                }),
            })
        }),
    )
}

pub fn welcome_text() -> impl IntoView {
    intro_text().child((
        intro_title().child("Compare timezones, fast"),
        intro_subtitle().child(ul().id("sub-headings").class("list-disc").child((
            inline_li().child("🙂 Pick your city."),
            inline_li().child("😀 Compare with another."),
            inline_li().child("😁 Keep adding more."),
        ))),
    ))
}

fn route_cities_page_title(slugs: &[&str]) -> String {
    if slugs.is_empty() {
        "What Time".to_string()
    } else {
        let titles: Vec<String> = slugs
            .iter()
            .map(|slug| format!("{} Time", city_slug_to_title(slug)))
            .collect();
        format!("{} | What Time", titles.join(" vs "))
    }
}

fn city_slug_to_title(slug: &str) -> String {
    if let Some(city) = find_city_by_slug(slug) {
        city.name.clone()
    } else {
        slug.split(['-', '_'])
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Whether the compare view should render instead of the welcome screen.
pub(crate) fn should_show_compare(cities_query: Option<String>) -> bool {
    !url_query_to_cities(cities_query.unwrap_or_default()).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_show_compare_when_zone_query_is_empty() {
        assert!(!should_show_compare(None));
        assert!(!should_show_compare(String::new().into()));
    }

    #[test]
    fn test_should_show_compare_when_zone_query_has_city() {
        assert!(should_show_compare(Some("london".into())));
        assert!(should_show_compare(Some("Europe__London".into())));
        assert!(should_show_compare(Some("london,paris".into())));
    }

    #[test]
    fn test_should_show_compare_when_zone_query_only_has_invalid_segments() {
        assert!(!should_show_compare(Some("Not_A_City,Also_Invalid".into())));
    }

    #[test]
    fn test_should_show_compare_when_zone_query_has_valid_and_invalid_segments() {
        assert!(should_show_compare(Some("Bad_City,london".into())));
    }

    #[test]
    fn test_route_cities_page_title_from_slugs() {
        assert_eq!(
            route_cities_page_title(&["london"]),
            "London Time | What Time"
        );
        assert_eq!(
            route_cities_page_title(&["london", "new-york"]),
            "London Time vs New York City Time | What Time"
        );
        assert_eq!(
            route_cities_page_title(&["london", "new-york", "paris"]),
            "London Time vs New York City Time vs Paris Time | What Time"
        );
    }
}
