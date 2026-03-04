use leptos::prelude::*;

#[component]
pub fn Placeholder(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <div class="text-center py-20">
            <h1 class="text-3xl font-bold text-gray-400">{title} " 🚧"</h1>
            <p class="text-gray-400 mt-3">"Coming soon..."</p>
        </div>
    }
}