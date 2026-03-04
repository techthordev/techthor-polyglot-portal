use crate::components::nav_link::NavLink;
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Navbar() -> impl IntoView {
    view! {
        <header class="border-b border-gray-200 shadow-sm">
            <div class="max-w-6xl mx-auto px-6 py-3 flex items-center justify-between">
                <A href="/" attr:class="no-underline">
                    <span class="text-2xl font-bold text-blue-600">"TechThorDev"</span>
                </A>
                <nav class="flex items-center gap-1">
                    <NavLink href="/" label="Home"/>
                    <NavLink href="/languages" label="Polyglot Stack"/>
                    <NavLink href="/mastery" label="Mastery Tracks"/>
                    <NavLink href="/projects" label="Projects"/>
                    <NavLink href="/about" label="About"/>
                    <a href="https://docs.techthordev.com.br"
                       target="_blank"
                       class="px-4 py-2 rounded text-sm font-medium text-gray-700 hover:bg-blue-50 hover:text-blue-600 transition-colors">
                        "Docs"
                    </a>
                </nav>
            </div>
        </header>
    }
}