use crate::components::background_blur;
use crate::pages::compare::sorted_cities_from_query;
use crate::timezone::City;
use chrono::prelude::*;
use chrono::Duration;
use chrono_tz::Tz;
use leptos::attr::custom::CustomAttr;
use leptos::html::{div, span, Div, HtmlElement};
use leptos::prelude::*;
use std::iter::zip;
use std::str::FromStr;

#[component]
pub fn Overlap(cities_query: Memo<Option<String>>) -> impl IntoView {
    let (get_cities, set_cities) = signal(Vec::<CityHours>::new());

    // Listen for the `zone` url query to change and when it does, re-render the cities.
    Effect::new(move || {
        // Trigger these actions when the url "zone" query changes.
        let query = cities_query.get().unwrap_or_default();
        let cities = sorted_cities_from_query(query);

        set_cities.set(get_cities_hours(cities));
    });

    background_blur().child(
        div()
            .attr("class", "grid grid-cols-25 gap-1 my-16")
            .child(move || {
                get_cities
                    .get()
                    .into_iter()
                    .map(|city| {
                        (
                            background_blur().child(
                                div()
                                    .attr("class", "w-full text-center md:py-2 tooltip")
                                    .attr("data-tip", city.name.clone())
                                    .child(city.emoji.clone()),
                            ),
                            hours_row(city),
                        )
                    })
                    .collect_view()
            }),
    )
}

fn hours_row(city: CityHours) -> impl IntoView {
    let hours = city.hours;

    hours
        .into_iter()
        .map(|hour| {
            hour_tooltip(format!("{} {} {}:00", city.emoji, city.name, hour.value))
                .child(hour_cell(hour))
        })
        .collect_view()
}

type HourTooltip = HtmlElement<Div, (CustomAttr<String, String>, CustomAttr<String, String>), ()>;

fn hour_tooltip(content: String) -> HourTooltip {
    div()
        .attr("class".into(), "tooltip".into())
        .attr("data-tip".into(), content)
}

fn hour_cell(hour: Hour) -> impl IntoView {
    let hour_colour = if hour.overlap {
        "bg-success text-success-content"
    } else if hour.value >= 9 && hour.value <= 17 {
        "bg-warning text-warning-content"
    } else {
        "bg-base-100 text-base-300"
    };

    div()
        .attr(
            "class",
            format!(
                "card border border-base-300 shadow-sm text-center h-full md:py-2 lg:p-2 {}",
                hour_colour
            ),
        )
        .child(
            span()
                .attr("class", "hidden md:block")
                .child(format!("{:02}", hour.value)),
        )
}

#[derive(Debug, PartialEq, Clone)]
struct CityHours {
    name: String,
    emoji: String,
    hours: Vec<Hour>,
}

#[derive(Debug, PartialEq, Clone)]
struct Hour {
    value: u32,
    overlap: bool,
}

/// Get a list of the 24 hours per day per city. Each hour states
/// if the working day overlaps with the equivalent hour in the other
/// cities.
fn get_cities_hours(cities: Vec<City>) -> Vec<CityHours> {
    get_cities_hours_at(cities, Utc::now())
}

fn get_cities_hours_at(cities: Vec<City>, mut time: DateTime<Utc>) -> Vec<CityHours> {
    let mut cities_hours = Vec::new();

    // Create one vector per city
    for city in &cities {
        cities_hours.push(CityHours {
            name: city.name.clone(),
            emoji: city.emoji.clone(),
            hours: Vec::new(),
        });
    }

    // Get the timezone of each city
    let timezones: Vec<Tz> = cities
        .into_iter()
        .map(|city| Tz::from_str(&city.timezone).unwrap_or(Tz::UTC))
        .collect();

    for _hour in 0..24 {
        let local_hours = timezones
            .clone()
            .into_iter()
            .map(|tz| time.clone().with_timezone(&tz).hour())
            .collect::<Vec<u32>>();

        let overlap = &local_hours.iter().all(|hour| (&9..=&17).contains(&hour));

        for (local_hour, city_hours) in zip(local_hours, &mut cities_hours) {
            city_hours.hours.push(Hour {
                value: local_hour,
                overlap: *overlap,
            });
        }

        time += Duration::hours(1);
    }

    cities_hours
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timezone::CITIES;

    #[test]
    fn test_can_generate_table_content_for_london_with_24_rows() {
        let hours = get_cities_hours_at(
            vec![
                CITIES.iter().find(|c| c.name == "London").unwrap().clone(),
                CITIES.iter().find(|c| c.name == "Paris").unwrap().clone(),
            ],
            Utc.with_ymd_and_hms(2020, 1, 1, 9, 0, 0).unwrap(),
        );

        assert_eq!(
            hours,
            vec![
                CityHours {
                    name: String::from("London"),
                    emoji: String::from("🇬🇧"),
                    hours: vec![
                        Hour {
                            value: 9,
                            overlap: true
                        },
                        Hour {
                            value: 10,
                            overlap: true
                        },
                        Hour {
                            value: 11,
                            overlap: true
                        },
                        Hour {
                            value: 12,
                            overlap: true
                        },
                        Hour {
                            value: 13,
                            overlap: true
                        },
                        Hour {
                            value: 14,
                            overlap: true
                        },
                        Hour {
                            value: 15,
                            overlap: true
                        },
                        Hour {
                            value: 16,
                            overlap: true
                        },
                        Hour {
                            value: 17,
                            overlap: false
                        },
                        Hour {
                            value: 18,
                            overlap: false
                        },
                        Hour {
                            value: 19,
                            overlap: false
                        },
                        Hour {
                            value: 20,
                            overlap: false
                        },
                        Hour {
                            value: 21,
                            overlap: false
                        },
                        Hour {
                            value: 22,
                            overlap: false
                        },
                        Hour {
                            value: 23,
                            overlap: false
                        },
                        Hour {
                            value: 0,
                            overlap: false
                        },
                        Hour {
                            value: 1,
                            overlap: false
                        },
                        Hour {
                            value: 2,
                            overlap: false
                        },
                        Hour {
                            value: 3,
                            overlap: false
                        },
                        Hour {
                            value: 4,
                            overlap: false
                        },
                        Hour {
                            value: 5,
                            overlap: false
                        },
                        Hour {
                            value: 6,
                            overlap: false
                        },
                        Hour {
                            value: 7,
                            overlap: false
                        },
                        Hour {
                            value: 8,
                            overlap: false
                        }
                    ]
                },
                CityHours {
                    name: String::from("Paris"),
                    emoji: String::from("🇫🇷"),
                    hours: vec![
                        Hour {
                            value: 10,
                            overlap: true
                        },
                        Hour {
                            value: 11,
                            overlap: true
                        },
                        Hour {
                            value: 12,
                            overlap: true
                        },
                        Hour {
                            value: 13,
                            overlap: true
                        },
                        Hour {
                            value: 14,
                            overlap: true
                        },
                        Hour {
                            value: 15,
                            overlap: true
                        },
                        Hour {
                            value: 16,
                            overlap: true
                        },
                        Hour {
                            value: 17,
                            overlap: true
                        },
                        Hour {
                            value: 18,
                            overlap: false
                        },
                        Hour {
                            value: 19,
                            overlap: false
                        },
                        Hour {
                            value: 20,
                            overlap: false
                        },
                        Hour {
                            value: 21,
                            overlap: false
                        },
                        Hour {
                            value: 22,
                            overlap: false
                        },
                        Hour {
                            value: 23,
                            overlap: false
                        },
                        Hour {
                            value: 0,
                            overlap: false
                        },
                        Hour {
                            value: 1,
                            overlap: false
                        },
                        Hour {
                            value: 2,
                            overlap: false
                        },
                        Hour {
                            value: 3,
                            overlap: false
                        },
                        Hour {
                            value: 4,
                            overlap: false
                        },
                        Hour {
                            value: 5,
                            overlap: false
                        },
                        Hour {
                            value: 6,
                            overlap: false
                        },
                        Hour {
                            value: 7,
                            overlap: false
                        },
                        Hour {
                            value: 8,
                            overlap: false
                        },
                        Hour {
                            value: 9,
                            overlap: false
                        }
                    ]
                }
            ]
        );
    }
}
