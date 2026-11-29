use crate::components::background_blur;
use crate::get_hours::get_hours;
use crate::pages::compare::sorted_cities_from_query;
use crate::timezone::City;
use crate::HOURS;
use leptos::html::{button, div, table, tbody, td, th, thead, time, tr};
use leptos::prelude::*;
use leptos::tachys::html::event::click;
use leptos_router::hooks::query_signal;

#[component]
pub fn Hours(cities_query: Memo<Option<String>>) -> impl IntoView {
    let (get_cities, set_cities) = signal(Vec::new());
    let (get_rows, set_rows) = signal(Vec::new());

    let (hours_query, set_hours_query) = query_signal::<usize>(HOURS);

    // Listen for the `zone` url query to change and when it does, re-render the cities.
    Effect::new(move || {
        // Trigger these actions when the url "zone" query changes.
        let query = cities_query.get().unwrap_or_default();
        let cities = sorted_cities_from_query(query);

        set_rows.set(get_hours(&cities, hours_query.get()));
        set_cities.set(cities);
    });

    div().child((
        background_blur().child(
            div().attr("class", "flex justify-center m-4 mt-16").child(
                table()
                    .attr("class", "table table-fixed text-center")
                    .child((
                        thead().child(table_header(get_cities)),
                        tbody().child({
                            move || get_rows.get().into_iter().map(table_row).collect_view()
                        }),
                    )),
            ),
        ),
        div()
            .attr("class", "flex justify-center m-4 mb-16")
            .child(background_blur().child(show_more_button(hours_query, set_hours_query))),
    ))
}

fn table_header(get_cities: ReadSignal<Vec<City>>) -> impl IntoView {
    tr().child(move || {
        get_cities
            .get()
            .into_iter()
            .map(|city| {
                let c = city.clone();
                th().child(c.name)
            })
            .collect_view()
    })
}

fn table_row(row: Vec<u32>) -> impl IntoView {
    tr().attr("class", "hover:bg-base-300").child(
        row.into_iter()
            .map(|cell| {
                td().child(
                    time()
                        .attr("datetime", format!("{}:00", cell))
                        .child(format!("{}:00", cell)),
                )
            })
            .collect_view(),
    )
}

fn show_more_button(
    hours_query: Memo<Option<usize>>,
    set_hours_query: SignalSetter<Option<usize>>,
) -> impl IntoView {
    button()
        .attr("type", "button")
        .attr("id", "hours_table_more_button")
        .attr("aria-label", "Button to show or hide more timezone hours")
        .attr("class", "btn btn-soft")
        .on(click, move |_| {
            let hours = toggle_hours(hours_query.get());
            set_hours_query.set(Some(hours))
        })
        .child({
            move || {
                if hours_query.get().is_none() || hours_query.get() == Some(5) {
                    "Show More"
                } else {
                    "Show Less"
                }
            }
        })
}

fn toggle_hours(current_hours: Option<usize>) -> usize {
    match current_hours {
        Some(24) => 5,
        Some(_) => 24,
        None => 24,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toggle_hours_to_5_with_no_input() {
        assert_eq!(toggle_hours(None), 24);
    }

    #[test]
    fn test_toggle_hours_to_5_with_24_hour_input() {
        assert_eq!(toggle_hours(Some(24)), 5);
    }

    #[test]
    fn test_toggle_hours_to_24_with_5_hour_input() {
        assert_eq!(toggle_hours(Some(5)), 24);
    }
}
