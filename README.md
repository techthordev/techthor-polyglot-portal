# TechThor Polyglot Portal

A full-stack web project built with **Rust + Leptos + Tailwind CSS v4**, serving as a learning platform and personal developer portal. This document explains how the project is structured, how all the pieces connect, and exactly what happens when you click a link.

---

## Table of Contents

1. [Tech Stack](#tech-stack)
2. [Project Structure](#project-structure)
3. [Dependencies & Cargo.toml](#dependencies--cargotoml)
4. [Build System: Trunk](#build-system-trunk)
5. [Tailwind CSS v4](#tailwind-css-v4)
6. [How Rust Modules Work](#how-rust-modules-work)
7. [How Leptos Components Work](#how-leptos-components-work)
8. [Scenario: Clicking "Polyglot Stack"](#scenario-clicking-polyglot-stack)
9. [Scenario: Clicking "Docs"](#scenario-clicking-docs)
10. [File Reference](#file-reference)

---

## Tech Stack

| Technology | Purpose | Angular Equivalent |
|---|---|---|
| **Rust** | Programming language | TypeScript |
| **Leptos** | Reactive, component-based UI framework | Angular |
| **leptos_router** | Client-side routing | Angular Router |
| **Trunk** | Build tool & dev server | Angular CLI (`ng serve`) |
| **Tailwind CSS v4** | Utility-first CSS framework | same |
| **WASM** | Rust compiles to WebAssembly, runs in the browser | — |

---

## Project Structure

```
techthor-polyglot-portal/
│
├── src/                        ← Rust source code
│   ├── main.rs                 ← Entry point: registers all modules & routes, starts the app
│   │
│   ├── layout/                 ← Page shell (wraps every page)
│   │   ├── mod.rs              ← makes layout modules visible to Rust
│   │   └── shell.rs            ← Hero Banner + Navbar + Footer wrapper
│   │
│   ├── components/             ← Reusable UI building blocks
│   │   ├── mod.rs              ← makes component modules visible to Rust
│   │   ├── navbar.rs           ← Navigation bar
│   │   ├── nav_link.rs         ← Single nav link with active highlighting
│   │   └── language_card.rs    ← Card for languages/frameworks
│   │
│   ├── pages/                  ← One file per route/page
│   │   ├── mod.rs              ← makes page modules visible to Rust
│   │   ├── home.rs             ← Home page "/"
│   │   ├── languages.rs        ← Polyglot Stack "/languages"
│   │   └── placeholder.rs      ← Placeholder for not-yet-built pages
│   │
│   └── assets/                 ← Static files
│       ├── banner.webp         ← Hero image at the top
│       ├── favicon.ico
│       └── icons/
│
├── index.html                  ← HTML entry point, processed by Trunk
├── input.css                   ← Tailwind CSS input file
├── Cargo.toml                  ← Dependencies (like package.json)
├── Cargo.lock                  ← Locked versions (like package-lock.json)
└── Trunk.toml                  ← Build configuration
```

---

## Dependencies & Cargo.toml

```toml
[package]
name = "techthor-polyglot-portal"
version = "0.1.0"
edition = "2024"

[dependencies]
console_error_panic_hook = "0.1.7"
leptos = { version = "0.8.17", features = ["csr"] }
leptos_router = { version = "0.8.12" }
```

### What does each dependency do?

**`console_error_panic_hook`**
When Rust crashes in the browser (a "panic"), this package makes the error readable in the browser console. Without it, you would only see a cryptic WASM error with no useful information.

**`leptos` with `features = ["csr"]`**
Leptos is the UI framework. `csr` stands for **Client-Side Rendering** — the entire app runs as WASM in the browser. There is also `ssr` (Server-Side Rendering), which is not needed here.

**`leptos_router`**
The routing library for Leptos. Enables navigation between pages without a real HTTP request — everything happens inside the browser (Single Page Application).

> `cargo` automatically downloads these packages from [crates.io](https://crates.io) — the npm equivalent for Rust.

---

## Build System: Trunk

Trunk is the Angular CLI equivalent for Leptos projects. It orchestrates everything needed for a build.

### Trunk.toml

```toml
[build]
dist = "dist"                    ← everything ends up here

[[hooks]]
stage = "pre_build"              ← runs BEFORE the Rust build
command = "sh"
command_arguments = ["-c", "mkdir -p dist && tailwindcss -i input.css -o dist/output.css"]
```

### What happens when you run `trunk serve`?

```
1. pre_build Hook:
   tailwindcss -i input.css -o dist/output.css
   → scans src/**/*.rs for Tailwind class names
   → generates dist/output.css with only the used classes

2. Rust Build:
   cargo build --target wasm32-unknown-unknown
   → compiles src/main.rs + all modules into WebAssembly
   → produces dist/techthor-polyglot-portal.wasm
   → produces dist/techthor-polyglot-portal.js  (WASM loader)

3. index.html processing:
   → <link data-trunk rel="css"> is resolved to a real CSS link
   → <link data-trunk rel="rust"> is replaced with <script src="...js">
   → dist/index.html is finalized

4. Dev server starts at http://127.0.0.1:8080
   → on any file change: automatic rebuild + browser refresh
```

### index.html explained

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>TechThor Polyglot Portal</title>
    <link data-trunk rel="css" href="dist/output.css" />     ← include Tailwind CSS
    <link rel="icon" data-trunk href="src/assets/favicon.ico" />
    <link data-trunk rel="copy-dir" href="src/assets" />     ← copy assets/ to dist/
  </head>
  <body>
    <link data-trunk rel="rust" />   ← compile Rust to WASM and inject the JS loader here
  </body>
</html>
```

`data-trunk` is the marker for Trunk — everything with this attribute is processed and transformed during the build.

---

## Tailwind CSS v4

### input.css

```css
@import "tailwindcss";
@source "./src/**/*.rs";
```

- `@import "tailwindcss"` loads the entire Tailwind v4 framework
- `@source "./src/**/*.rs"` tells Tailwind: "scan all `.rs` files for class names"

In Tailwind v4 there is no `tailwind.config.js` anymore. Everything is configured through CSS.

### How Tailwind finds the classes

Tailwind reads all `.rs` files and looks for known utility class names like `flex`, `gap-4`, `text-blue-600` etc. Only the classes that are actually used get written into `dist/output.css`. This keeps the CSS file small and optimized.

---

## How Rust Modules Work

In Rust, every file must be explicitly declared before it can be used. This is done with the `mod` keyword.

### main.rs — the entry point

```rust
mod components;   // → look in src/components/mod.rs
mod layout;       // → look in src/layout/mod.rs
mod pages;        // → look in src/pages/mod.rs
```

### src/components/mod.rs — the inventory list

```rust
pub mod language_card;   // → src/components/language_card.rs is now available
pub mod navbar;          // → src/components/navbar.rs is now available
pub mod nav_link;        // → src/components/nav_link.rs is now available
```

`pub` means "public" — other modules are allowed to import and use this.

### Importing a component

```rust
// In src/layout/shell.rs:
use crate::components::navbar::Navbar;
//   ^^^^^  ^^^^^^^^^^^^  ^^^^^^  ^^^^^
//   root   folder        file    struct/function name
```

`crate` means "the current project" — always navigating from `main.rs` downward.

---

## How Leptos Components Work

A Leptos component is a Rust function with the `#[component]` attribute.

```rust
#[component]
fn Home() -> impl IntoView {
    view! {
        <h1 class="text-3xl font-bold">"TechThorDev ⚡"</h1>
    }
}
```

- `#[component]` — Leptos macro that registers this function as a UI component
- `impl IntoView` — return type meaning "something that can be rendered"
- `view! { ... }` — macro that converts JSX-like HTML syntax into Rust code

### Component with Props

```rust
#[component]
pub fn LanguageCard(
    icon: &'static str,    // props are defined as function parameters
    name: &'static str,
    desc: &'static str,
) -> impl IntoView {
    view! {
        <div class="rounded-xl border p-5">
            <span>{icon}</span>
            <span>{name}</span>
            <p>{desc}</p>
        </div>
    }
}
```

Usage:
```rust
<LanguageCard icon="🦀" name="Rust" desc="System programming..."/>
```

### Component with Children (Slot)

```rust
#[component]
pub fn Shell(children: Children) -> impl IntoView {
    view! {
        <div>
            <Navbar/>
            <main>{children()}</main>   ← page content is inserted here
            <Footer/>
        </div>
    }
}
```

`children` is the equivalent of `<ng-content>` in Angular or `{children}` in React. Whatever you place inside `<Shell>...</Shell>` gets rendered at `{children()}`.

---

## Scenario: Clicking "Polyglot Stack"

Here is the complete path — from mouse click to rendered page.

### Step 1 — The link in navbar.rs

```
File:        src/components/navbar.rs
Used by:     src/layout/shell.rs
Uses:        src/components/nav_link.rs
```

```rust
<NavLink href="/languages" label="Polyglot Stack"/>
```

`NavLink` is a custom component from `nav_link.rs` that wraps the Leptos router `<A>` component.

### Step 2 — NavLink intercepts the click (nav_link.rs)

```
File:        src/components/nav_link.rs
Used by:     src/components/navbar.rs
Uses:        leptos_router::hooks::use_location
             leptos_router::components::A
```

```rust
#[component]
pub fn NavLink(href: &'static str, label: &'static str) -> impl IntoView {
    let location = use_location();   // reactively observe the current URL path

    let is_active = move || {
        let path = location.pathname.get();
        path.starts_with(href)       // is this link currently active?
    };

    view! {
        <A href=href attr:class=move || {
            if is_active() {
                "... bg-blue-50 text-blue-600 ..."   ← active style
            } else {
                "... text-gray-700 ..."              ← default style
            }
        }>
            {label}
        </A>
    }
}
```

`<A>` (capital A) is the Leptos Router component for internal links. It intercepts the click, prevents a real HTTP request, and handles the navigation entirely inside the browser.

### Step 3 — Router matches the route (main.rs)

```
File:        src/main.rs
Uses:        leptos_router, all pages/*
```

```rust
<Routes fallback=|| view! { <Placeholder title="404"/> }>
    <Route path=path!("/") view=Home/>
    <Route path=path!("/languages") view=Languages/>   ← this route matches!
    <Route path=path!("/mastery") view=.../>
    ...
</Routes>
```

`leptos_router` compares `/languages` against all registered routes and finds a match. No server is involved — this all happens in the browser's memory.

### Step 4 — Languages component is rendered (pages/languages.rs)

```
File:        src/pages/languages.rs
Used by:     src/main.rs  (via <Route path="/languages" view=Languages/>)
Uses:        src/components/language_card.rs
```

```rust
#[component]
pub fn Languages() -> impl IntoView {
    view! {
        <h1>"My Core Development Stack"</h1>
        <Section title="Backend Languages">
            <LanguageCard icon="☕" name="Java" desc="..."/>
            <LanguageCard icon="🐍" name="Python" desc="..."/>
            <LanguageCard icon="🦀" name="Rust" desc="..."/>
        </Section>
    }
}
```

Leptos replaces the old page content in `<main>` with the output of the `Languages` component.

### Step 5 — NavLink updates itself reactively

`use_location()` in `nav_link.rs` is a reactive signal — it automatically detects that the URL path has changed. Every `NavLink` instance re-evaluates `is_active()`. The "Polyglot Stack" link now returns `true` and gets `bg-blue-50 text-blue-600`. All other links return `false` and stay gray.

### Full summary: Polyglot Stack click

```
Click on <NavLink href="/languages" label="Polyglot Stack">
    └── <A href="/languages"> intercepts the click
    └── No HTTP request is made — the browser stays on the same page
    └── leptos_router updates the URL in the address bar to /languages
    └── <Routes> finds the matching <Route path="/languages" view=Languages/>
    └── Languages() component is rendered inside <main>
    └── use_location() in all NavLinks triggers re-evaluation
    └── "Polyglot Stack" link receives active styles (bg-blue-50 text-blue-600)
    └── All other links return to default gray styles
```

---

## Scenario: Clicking "Docs"

Docs is an **external link** — it behaves completely differently from internal links.

### The link in navbar.rs

```
File:        src/components/navbar.rs
```

```rust
<a href="https://docs.techthordev.com.br"
   target="_blank"
   class="px-4 py-2 rounded text-sm ...">
    "Docs"
</a>
```

Notice: this uses a regular HTML `<a>` tag, **not** the Leptos `<A>` component. This distinction is critical.

| `<A href="...">` (Leptos Router) | `<a href="...">` (plain HTML) |
|---|---|
| Internal navigation only | Works for any URL including external |
| No HTTP request — browser stays on the same page | Real HTTP request to the target server |
| URL changes without page reload | Opens in a new tab (`target="_blank"`) |
| Active highlighting possible via `use_location()` | No active highlighting |
| leptos_router is fully in control | The browser handles it natively |

### What happens when you click?

```
Click on <a href="https://docs.techthordev.com.br" target="_blank">
    └── Browser opens a new tab (because of target="_blank")
    └── A real HTTP GET request is sent to docs.techthordev.com.br
    └── Leptos and leptos_router are NOT involved at all
    └── The current SPA remains completely unchanged in the original tab
    └── No route matching, no component rendering, no reactive updates
```

The `leptos_router` never even sees this click — it is completely outside the routing system.

---

## File Reference

Every file with its connections:

### `src/main.rs`
- **Purpose:** Entry point — registers modules, defines all routes, mounts the app to the DOM
- **Registers:** `mod components`, `mod layout`, `mod pages`
- **Uses:** `layout::shell::Shell`, all `pages::*`, `leptos_router`
- **Used by:** nobody — this is the start of the entire chain

### `src/layout/mod.rs`
- **Purpose:** Makes the `shell` module visible to the rest of the project
- **Content:** `pub mod shell;`
- **Registered in:** `main.rs` via `mod layout;`

### `src/layout/shell.rs`
- **Purpose:** Wrapper component — contains Hero Banner, Navbar, main content slot, Footer
- **Uses:** `crate::components::navbar::Navbar`
- **Used by:** `main.rs` → wraps all page content inside `<Shell>...</Shell>`

### `src/components/mod.rs`
- **Purpose:** Makes all component modules visible to the rest of the project
- **Content:** `pub mod navbar`, `pub mod nav_link`, `pub mod language_card`
- **Registered in:** `main.rs` via `mod components;`

### `src/components/navbar.rs`
- **Purpose:** Renders the navigation bar with the logo and all navigation links
- **Uses:** `crate::components::nav_link::NavLink`, `leptos_router::components::A`
- **Used by:** `src/layout/shell.rs`

### `src/components/nav_link.rs`
- **Purpose:** Single navigation link with automatic active highlighting based on the current URL
- **Uses:** `leptos_router::hooks::use_location`, `leptos_router::components::A`
- **Used by:** `src/components/navbar.rs`

### `src/components/language_card.rs`
- **Purpose:** Reusable card component displaying a language/framework with icon, name, and description
- **Uses:** Leptos only
- **Used by:** `src/pages/languages.rs`

### `src/pages/mod.rs`
- **Purpose:** Makes all page modules visible to the rest of the project
- **Content:** `pub mod home`, `pub mod languages`, `pub mod placeholder`
- **Registered in:** `main.rs` via `mod pages;`

### `src/pages/home.rs`
- **Purpose:** Home page — rendered at route `/`
- **Uses:** Leptos only
- **Used by:** `main.rs` → `<Route path="/" view=Home/>`

### `src/pages/languages.rs`
- **Purpose:** Polyglot Stack page — rendered at route `/languages`
- **Uses:** `crate::components::language_card::LanguageCard`
- **Used by:** `main.rs` → `<Route path="/languages" view=Languages/>`

### `src/pages/placeholder.rs`
- **Purpose:** Placeholder component for routes that are not yet implemented
- **Uses:** Leptos only
- **Used by:** `main.rs` → all not-yet-built routes (mastery, projects, about, docs)

---

## Next Steps

- [ ] Firebase Hosting deploy via `trunk build --release`
- [ ] GitHub Actions workflow for automatic deploy on push
- [ ] Implement remaining pages (Mastery Tracks, Projects, About)
- [ ] Reactive state with Leptos Signals
- [ ] Logo image in the navbar
- [ ] Social icons in the footer