use crate::components::navbar::Navbar;
use leptos::prelude::*;

#[component]
pub fn Shell(children: Children) -> impl IntoView {
    view! {
        <div class="min-h-screen flex flex-col">

            <div class="w-full h-40 overflow-hidden">
                <img src="assets/background.png" alt="TechThorDev Banner" class="w-full h-full object-cover"/>
            </div>
            
            <Navbar/>

            <main class="flex-1 max-w-6xl w-full mx-auto px-6 py-10">
                {children()}
            </main>

            <footer class="border-t border-gray-200 py-6 text-center text-sm text-gray-500">
                "© 2025 Thorsten Fey - TechThor. All rights reserved."
            </footer>
        </div>
    }
}