//! Leptos UI: components and pages, shared by server rendering and hydration.

mod spike;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use spike::OwnershipSpike;

/// The HTML document around the app. Only the server renders it; the browser hydrates `<App/>`.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>"rustacean-3d"</title>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

/// The routes (docs/11 §2).
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <Routes fallback=|| "Page not found.">
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("spike/ownership") view=OwnershipSpike/>
                </Routes>
            </main>
        </Router>
    }
}

/// The hello page (docs/11 §4): a heading and a button that counts its clicks.
#[component]
fn HomePage() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <h1>"rustacean-3d"</h1>
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "Clicked " {count} " times"
        </button>
    }
}

/// Browser entry point: attaches the event handlers to the HTML the server already sent.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}

#[cfg(test)]
mod tests {
    use super::HomePage;
    use leptos::prelude::*;

    /// AC-001-1, server-rendered part: the page shows the title and the counter at 0.
    #[test]
    fn app_renders_title_and_counter_at_zero() {
        let html = Owner::new().with(|| view! { <HomePage/> }.to_html());

        // Leptos marks text-node boundaries with `<!>` for hydration; remove them to read the text.
        let text = html.replace("<!>", "");
        assert!(text.contains("<h1>rustacean-3d</h1>"), "{html}");
        assert!(text.contains("Clicked 0 times"), "{html}");
    }
}
