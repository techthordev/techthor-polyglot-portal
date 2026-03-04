use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

#[component]
pub fn NavLink(href: &'static str, label: &'static str) -> impl IntoView {
    let location = use_location();

    let is_active = move || {
        let path = location.pathname.get();
        if href == "/" {
            path == "/"
        } else {
            path.starts_with(href)
        }
    };

    view! {
        <A href=href attr:class=move || {
            if is_active() {
                "px-4 py-2 rounded text-sm font-medium bg-blue-50 text-blue-600 transition-colors"
            } else {
                "px-4 py-2 rounded text-sm font-medium text-gray-700 hover:bg-blue-50 hover:text-blue-600 transition-colors"
            }
        }>
            {label}
        </A>
    }
}