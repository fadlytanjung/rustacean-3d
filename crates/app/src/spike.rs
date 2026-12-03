//! The ownership spike page (spec 001, AC-001-5, docs/11 §4): the Bevy scene in a canvas, with the
//! words around it in HTML so screen readers can read them and the scene module stays small.

use leptos::prelude::*;

const LOADING: &str = "Loading the 3D scene…";

/// `/spike/ownership`: `let s2 = s1;` as a 3D scene.
#[component]
pub fn OwnershipSpike() -> impl IntoView {
    let status = RwSignal::new(String::from(LOADING));
    let ready = RwSignal::new(false);
    let play = start_scene(status, ready);

    view! {
        <h1>"Ownership: a move"</h1>
        <pre><code>"let s1 = String::from(\"hello\");\nlet s2 = s1;"</code></pre>
        <div style="width: 100%; max-width: 960px; aspect-ratio: 16 / 9">
            <canvas id="scene" tabindex="0" aria-label="3D scene: the value moves from s1 to s2"></canvas>
        </div>
        <ul>
            <li>"s1: the blue arm, left"</li>
            <li>"s2: the green arm, right"</li>
            <li>"The value: the orange crate; its straps take its owner's colour"</li>
        </ul>
        <p>
            <button id="play" disabled=move || !ready.get() on:click=move |_| play()>
                "Play / reset"
            </button>
            " Or focus the scene and press Space."
        </p>
        <p id="scene-status" aria-live="polite">{status}</p>
        <p>
            "The string's owner is s1. " <code>"let s2 = s1;"</code>
            " moves it to s2: the crate jumps to the green arm, and the blue arm turns grey because s1 still exists but can no longer be used."
        </p>
    }
}

/// On the server there is no scene: the page renders in its loading state and Play does nothing.
#[cfg(not(feature = "hydrate"))]
fn start_scene(_status: RwSignal<String>, _ready: RwSignal<bool>) -> impl Fn() + Copy {
    || {}
}

/// In the browser: after hydration, start the scene module, then report the renderer and enable
/// Play. Returns what the Play button calls.
#[cfg(feature = "hydrate")]
fn start_scene(status: RwSignal<String>, ready: RwSignal<bool>) -> impl Fn() + Copy {
    // `js_sys` values cannot cross threads, so the started scene lives in local (not Send) storage.
    let scene = StoredValue::new_local(None::<browser::Scene>);

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            match browser::Scene::start().await {
                Ok(started) => {
                    status.set(format!("Scene ready ({}).", started.renderer));
                    scene.set_value(Some(started));
                    ready.set(true);
                }
                Err(error) => {
                    status.set(
                        "The 3D scene could not load. The text below explains the move.".into(),
                    );
                    leptos::logging::error!("scene did not start: {error:?}");
                }
            }
        });
    });

    move || {
        scene.with_value(|scene| {
            if let Some(Err(error)) = scene.as_ref().map(browser::Scene::play) {
                leptos::logging::error!("play failed: {error:?}");
            }
        })
    }
}

/// The browser side: renderer check, module loading and the calls into the scene module.
#[cfg(feature = "hydrate")]
mod browser {
    use js_sys::{Function, Promise, Reflect};
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;

    // The one line of JS: `import()` is syntax, so Rust cannot call it (constitution P11, docs/05 §2).
    #[wasm_bindgen(inline_js = "export function import_module(url) { return import(url); }")]
    extern "C" {
        #[wasm_bindgen(catch)]
        async fn import_module(url: &str) -> Result<JsValue, JsValue>;
    }

    /// A scene module that has started drawing in `<canvas id="scene">`.
    pub struct Scene {
        pub renderer: &'static str,
        module: JsValue,
    }

    impl Scene {
        /// Picks the renderer, loads its module from `/scenes/<renderer>/` and starts it.
        pub async fn start() -> Result<Scene, JsValue> {
            let renderer = if has_webgpu().await {
                "webgpu"
            } else {
                "webgl2"
            };
            let module = import_module(&format!("/scenes/{renderer}/scenes.js")).await?;
            // The module's default export fetches the .wasm and runs its `start()` (Bevy).
            let init = Promise::from(call(&module, "default")?);
            JsFuture::from(init).await?;
            Ok(Scene { renderer, module })
        }

        /// Plays the move, or resets it once done: the module's exported `play()`.
        pub fn play(&self) -> Result<(), JsValue> {
            call(&self.module, "play").map(drop)
        }
    }

    /// True when the browser has WebGPU and gives an adapter; any error means WebGL2.
    async fn has_webgpu() -> bool {
        let adapter = async {
            let navigator = Reflect::get(&js_sys::global(), &"navigator".into())?;
            let gpu = Reflect::get(&navigator, &"gpu".into())?;
            if gpu.is_undefined() {
                return Ok(JsValue::NULL);
            }
            JsFuture::from(Promise::from(call(&gpu, "requestAdapter")?)).await
        };
        matches!(adapter.await, Ok(adapter) if !adapter.is_null())
    }

    /// Calls `target.name()` with no arguments.
    fn call(target: &JsValue, name: &str) -> Result<JsValue, JsValue> {
        let function: Function = Reflect::get(target, &name.into())?.dyn_into()?;
        function.call0(target)
    }
}

#[cfg(test)]
mod tests {
    use super::OwnershipSpike;
    use leptos::prelude::*;

    /// AC-001-5, page part: the canvas, the code line, the s1/s2 labels, a disabled Play button and
    /// the loading status are rendered on the server.
    #[test]
    fn spike_page_renders_canvas_code_labels_and_play() {
        let html = Owner::new().with(|| view! { <OwnershipSpike/> }.to_html());

        assert!(html.contains(r#"<canvas id="scene""#), "{html}");
        assert!(html.contains("let s2 = s1;"), "{html}");
        assert!(
            html.contains("s1: the blue arm") && html.contains("s2: the green arm"),
            "{html}"
        );
        assert!(html.contains(r#"<button id="play" disabled"#), "{html}");
        assert!(html.contains("Loading the 3D scene…"), "{html}");
    }
}
