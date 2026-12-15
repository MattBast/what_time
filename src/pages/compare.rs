use crate::components::{BackgroundBlur, TimezoneCard};
use crate::timezone::City;
use leptos::prelude::*;

#[component]
pub fn Compare(cities: ReadSignal<Vec<City>>, time_query: ReadSignal<i64>) -> impl IntoView {
    view! {
        <BackgroundBlur>
            <div class="flex justify-center w-full overflow-x-auto px-2 pt-4 mt-8">
                <div class="flex flex-wrap justify-center gap-4">
                    <For
                        each=move || cities.get()
                        key=|city| city.slug.clone()
                        children=move |city| {
                            let c = city.clone();
                            view! {
                                <TimezoneCard
                                    city=c
                                    time_query
                                />
                            }
                        }
                    />
                </div>
            </div>
        </BackgroundBlur>
    }
}
