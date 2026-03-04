mod components;
mod layout;
mod pages;

use layout::shell::Shell;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use pages::{about::About, home::Home, languages::Languages, placeholder::Placeholder};

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <Shell>
                <Routes fallback=|| view! { <Placeholder title="404 — Not Found"/> }>
                    <Route path=path!("/") view=Home/>
                    <Route path=path!("/languages") view=Languages/>
                    <Route path=path!("/mastery") view=move || view! { <Placeholder title="Mastery Tracks"/> }/>
                    <Route path=path!("/projects") view=move || view! { <Placeholder title="Projects"/> }/>
                    <Route path=path!("/about") view=About/>
                    <Route path=path!("/docs") view=move || view! { <Placeholder title="Docs"/> }/>
                </Routes>
            </Shell>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
