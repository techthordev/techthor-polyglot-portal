use leptos::prelude::*;

#[component]
pub fn LanguageCard(
    icon: &'static str,
    name: &'static str,
    desc: &'static str,
) -> impl IntoView {
    view! {
        <div class="rounded-xl border border-gray-200 bg-gray-50 p-5 border-l-4 border-l-blue-500 shadow-sm hover:shadow-md transition-shadow">
            <div class="flex items-center gap-3 mb-3">
                <span class="text-2xl">{icon}</span>
                <span class="font-bold text-gray-800">{name}</span>
            </div>
            <p class="text-sm text-gray-600">{desc}</p>
        </div>
    }
}