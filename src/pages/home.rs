use leptos::prelude::*;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <div class="max-w-2xl mx-auto text-center py-10">
            <h1 class="text-4xl font-bold text-blue-600 mb-6">"Welcome to TechThorDev ⚡"</h1>
            <p class="text-gray-700 mb-4">
                "This platform is the central space where I document my growth in software development. "
                "It brings together all learning paths, study notes, practical projects, and tools I work with "
                "across backend, frontend, databases, Linux, and modern programming languages."
            </p>
            <p class="text-gray-700">
                "My focus is on learning through real projects, clean architecture, and consistent practice "
                "— building skills step by step and applying concepts through hands-on work."
            </p>
        </div>
    }
}