use crate::components::language_card::LanguageCard;
use leptos::prelude::*;

#[component]
pub fn Languages() -> impl IntoView {
    view! {
        <div class="py-10">
            <h1 class="text-4xl font-bold text-blue-600 text-center mb-4">
                "My Core Development Stack"
            </h1>
            <p class="text-center text-blue-500 mb-12">
                "A comprehensive look at the languages, frameworks, and tools I master."
            </p>

            <Section title="Backend Languages">
                <LanguageCard icon="☕" name="Java" desc="The foundation for robust, cross-platform enterprise applications."/>
                <LanguageCard icon="🐍" name="Python" desc="Versatile language used for scripting, data science, and web APIs."/>
                <LanguageCard icon="🦀" name="Rust" desc="System programming focused on safety and high performance."/>
            </Section>

            <Section title="Frameworks">
                <LanguageCard icon="🌱" name="Spring" desc="Microservice-ready, convention-over-configuration Java framework."/>
                <LanguageCard icon="⚡" name="FastAPI" desc="Modern, fast, high-performance web framework for Python."/>
                <LanguageCard icon="🌐" name="Leptos" desc="Full-stack web framework for Rust with fine-grained reactivity."/>
            </Section>
        </div>
    }
}

#[component]
fn Section(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="mb-12">
            <h2 class="text-xl font-semibold text-gray-500 mb-4 pb-2 border-b border-blue-400">
                {title}
            </h2>
            <div class="grid grid-cols-3 gap-6">
                {children()}
            </div>
        </section>
    }
}