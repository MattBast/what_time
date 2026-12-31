use crate::components::background_blur;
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
pub fn Overlap(cities: ReadSignal<Vec<City>>) -> impl IntoView {
    let city_hours = move || get_cities_hours(cities.get());

    div().child(move || {
        if cities.get().len() > 1 {
            (overlap(city_hours()), overlap_text(city_hours())).into_any()
        } else {
            div().into_any()
        }
    })
}

fn overlap(city_hours: Vec<CityHours>) -> impl IntoView {
    background_blur().child(
        div()
            .attr("class", "w-full min-w-0 overflow-x-auto mb-4")
            .child(div().attr("class", "grid grid-cols-25 gap-1").child({
                city_hours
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
            })),
    )
}

fn overlap_text(city_hours: Vec<CityHours>) -> impl IntoView {
    let overlapping_hours_count = count_overlap(&city_hours);

    let hour_word = if overlapping_hours_count > 1 {
        "hours"
    } else {
        "hour"
    };

    background_blur().child(div().class("mb-16 text-center text-sm").child(format!(
        "{} have {} overlapping working {}, assuming a working day starts at 9:00 and ends at 18:00.",
        list_overlap_cities(&city_hours),
        overlapping_hours_count,
        hour_word
    )))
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
        "bg-neutral text-neutral-content"
    } else if hour.value >= 9 && hour.value <= 17 {
        "bg-base-300 text-base-content"
    } else {
        "bg-base-100 text-base-300"
    };

    div()
        .attr(
            "class",
            format!(
                "card border border-base-300 shadow-sm flex content-center justify-center text-center h-full md:py-1 lg:p-2 {}",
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

// Count how many hours in a cities working day overlap with the other
// cities working days.
fn count_overlap(city_hours: &[CityHours]) -> usize {
    match city_hours.first() {
        Some(city) => city.hours.iter().filter(|hour| hour.overlap).count(),
        None => 0,
    }
}

// List the city names displayed in the overlap visual
fn list_overlap_cities(city_hours: &[CityHours]) -> String {
    match city_hours.split_last() {
        Some((last, [])) => last.name.clone(),
        Some((last, rest)) => format!(
            "{} and {}",
            rest.iter()
                .map(|city| city.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            last.name
        ),
        None => String::new(),
    }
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

    #[test]
    fn test_can_count_overlapping_hours() {
        // Many of the hours have been removed from this example to make
        // the test legible.
        let city_hours = vec![
            CityHours {
                name: String::from("London"),
                emoji: String::from("🇬🇧"),
                hours: vec![
                    Hour {
                        value: 9,
                        overlap: true,
                    },
                    Hour {
                        value: 10,
                        overlap: false,
                    },
                    Hour {
                        value: 11,
                        overlap: false,
                    },
                ],
            },
            CityHours {
                name: String::from("Shanghai"),
                emoji: String::from("🇨🇳"),
                hours: vec![
                    Hour {
                        value: 16,
                        overlap: false,
                    },
                    Hour {
                        value: 17,
                        overlap: true,
                    },
                    Hour {
                        value: 18,
                        overlap: false,
                    },
                ],
            },
        ];

        assert_eq!(count_overlap(&city_hours), 1);
    }

    #[test]
    fn test_can_count_overlapping_hours_from_three_cities() {
        // Many of the hours have been removed from this example to make
        // the test legible.
        let city_hours = vec![
            CityHours {
                name: String::from("London"),
                emoji: String::from("🇬🇧"),
                hours: vec![
                    Hour {
                        value: 9,
                        overlap: true,
                    },
                    Hour {
                        value: 10,
                        overlap: false,
                    },
                    Hour {
                        value: 11,
                        overlap: false,
                    },
                ],
            },
            CityHours {
                name: String::from("Shanghai"),
                emoji: String::from("🇨🇳"),
                hours: vec![
                    Hour {
                        value: 16,
                        overlap: false,
                    },
                    Hour {
                        value: 17,
                        overlap: true,
                    },
                    Hour {
                        value: 18,
                        overlap: false,
                    },
                ],
            },
            CityHours {
                name: String::from("Beijing"),
                emoji: String::from("🇨🇳"),
                hours: vec![
                    Hour {
                        value: 16,
                        overlap: false,
                    },
                    Hour {
                        value: 17,
                        overlap: true,
                    },
                    Hour {
                        value: 18,
                        overlap: false,
                    },
                ],
            },
        ];

        assert_eq!(count_overlap(&city_hours), 1);
    }

    #[test]
    fn test_can_count_zero_overlapping_hours() {
        // Many of the hours have been removed from this example to make
        // the test legible.
        let city_hours = vec![
            CityHours {
                name: String::from("Anchorage"),
                emoji: String::from("🇺🇸"),
                hours: vec![
                    Hour {
                        value: 9,
                        overlap: false,
                    },
                    Hour {
                        value: 10,
                        overlap: false,
                    },
                    Hour {
                        value: 11,
                        overlap: false,
                    },
                ],
            },
            CityHours {
                name: String::from("London"),
                emoji: String::from("🇬🇧"),
                hours: vec![
                    Hour {
                        value: 9,
                        overlap: false,
                    },
                    Hour {
                        value: 10,
                        overlap: false,
                    },
                    Hour {
                        value: 11,
                        overlap: false,
                    },
                ],
            },
        ];

        assert_eq!(count_overlap(&city_hours), 0);
    }

    #[test]
    fn test_can_list_one_city_name() {
        let city_hours = vec![CityHours {
            name: String::from("London"),
            emoji: String::from("🇬🇧"),
            hours: vec![],
        }];

        assert_eq!(list_overlap_cities(&city_hours), String::from("London"));
    }

    #[test]
    fn test_can_list_two_city_names() {
        let city_hours = vec![
            CityHours {
                name: String::from("Anchorage"),
                emoji: String::from("🇺🇸"),
                hours: vec![],
            },
            CityHours {
                name: String::from("London"),
                emoji: String::from("🇬🇧"),
                hours: vec![],
            },
        ];

        assert_eq!(
            list_overlap_cities(&city_hours),
            String::from("Anchorage and London")
        );
    }

    #[test]
    fn test_can_list_three_city_names() {
        let city_hours = vec![
            CityHours {
                name: String::from("Anchorage"),
                emoji: String::from("🇺🇸"),
                hours: vec![],
            },
            CityHours {
                name: String::from("London"),
                emoji: String::from("🇬🇧"),
                hours: vec![],
            },
            CityHours {
                name: String::from("Beijing"),
                emoji: String::from("🇨🇳"),
                hours: vec![],
            },
        ];

        assert_eq!(
            list_overlap_cities(&city_hours),
            String::from("Anchorage, London and Beijing")
        );
    }
}
