use crate::components::BackgroundBlur;
use crate::get_hours::get_hours;
use crate::pages::compare::sorted_cities_from_query;
use crate::HOURS;
use leptos::prelude::*;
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

    view! {
        <BackgroundBlur>
            <div class="flex justify-center m-4 mt-16">
                <table class="table table-fixed text-center">
                    <thead>
                        <tr>
                            <For
                                each=move || get_cities.get()
                                key=|city| city.slug.clone()
                                children=move |city| {
                                    let c = city.clone();
                                    view! {
                                        <th>{c.name}</th>
                                    }
                                }
                            />
                        </tr>
                    </thead>
                    <tbody>
                        {
                            move || get_rows
                                .get()
                                .into_iter()
                                .map(|row| view! { <tr class="hover:bg-base-300">{
                                    row.into_iter()
                                        .map(|cell| view! {
                                            <td>
                                                <time datetime=format!("{}:00", cell)>
                                                    {format!("{}:00", cell)}
                                                </time>
                                            </td>
                                        })
                                        .collect_view()
                                    }</tr>})
                                .collect_view()
                        }
                </tbody>
              </table>
            </div>
        </BackgroundBlur>

        <div class="flex justify-center m-4 mb-16">
            <BackgroundBlur>
                <button
                    type="button"
                    id="hours_table_more_button"
                    aria-label="Button to show or hide more timezone hours"
                    class="btn btn-soft"
                    on:click=move |_| {
                        let hours = toggle_hours(hours_query.get());
                        set_hours_query.set(Some(hours))
                    }
                >
                    {move || if hours_query.get().is_none() || hours_query.get() == Some(5) {
                        "Show More"
                    } else {
                        "Show Less"
                    }}

                </button>
            </BackgroundBlur>
        </div>
    }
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
