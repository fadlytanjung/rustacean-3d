//! `cargo xtask build-scenes`: the scene WebAssembly for the browser (AC-001-6).
//!
//! Once per renderer, because Bevy cannot build WebGPU and WebGL2 into one module:
//! 1. cargo builds `scenes` as a `cdylib` with the size-first `wasm-release` profile;
//! 2. wasm-bindgen writes the JavaScript glue;
//! 3. wasm-opt `-Oz` shrinks the module;
//! 4. Brotli compresses it, as it will be served.
//!
//! Output: `public/scenes/<renderer>/scenes.js`, `scenes_bg.wasm`, `scenes_bg.wasm.br` (git-ignored).

use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use wasm_bindgen_cli_support::Bindgen;
use wasm_opt::{Feature, OptimizationOptions};

/// Browser renderers; each becomes its own module.
pub(crate) const RENDERERS: [&str; 2] = ["webgl2", "webgpu"];
const TARGET: &str = "wasm32-unknown-unknown";
const PROFILE: &str = "wasm-release";

/// Byte sizes after each step.
struct Sizes {
    cargo: u64,
    optimized: u64,
    brotli: u64,
}

pub fn build_all() -> Result<()> {
    let root = workspace_root();
    for renderer in RENDERERS {
        let sizes = build(&root, renderer)?;
        println!(
            "{renderer}: cargo {} bytes -> wasm-opt -Oz {} bytes -> Brotli {} bytes",
            sizes.cargo, sizes.optimized, sizes.brotli
        );
    }
    Ok(())
}

fn build(root: &Path, renderer: &str) -> Result<Sizes> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(root)
        .args(["rustc", "-p", "scenes", "--lib", "--crate-type", "cdylib"])
        .args([
            "--profile",
            PROFILE,
            "--target",
            TARGET,
            "--features",
            renderer,
        ])
        .status()
        .context("could not run cargo")?;
    if !status.success() {
        bail!("cargo could not build scenes for {renderer}");
    }
    let built = root
        .join("target")
        .join(TARGET)
        .join(PROFILE)
        .join("scenes.wasm");

    let out_dir = module_dir(root, renderer);
    fs::create_dir_all(&out_dir)?;
    Bindgen::new()
        .input_path(&built)
        .web(true)?
        .typescript(false)
        // Keep `new URL('scenes_bg.wasm', import.meta.url)` so `init()` finds its .wasm next to the JS;
        // the library (unlike the CLI) omits it by default.
        .omit_default_module_path(false)
        .generate(&out_dir)
        .context("wasm-bindgen failed")?;

    let wasm = out_dir.join("scenes_bg.wasm");
    OptimizationOptions::new_optimize_for_size_aggressively()
        // The WebAssembly features rustc emits by default for this target.
        .enable_feature(Feature::BulkMemory)
        .enable_feature(Feature::BulkMemoryOpt)
        .enable_feature(Feature::CallIndirectOverlong)
        .enable_feature(Feature::Multivalue)
        .enable_feature(Feature::MutableGlobals)
        .enable_feature(Feature::ReferenceTypes)
        .enable_feature(Feature::SignExt)
        .enable_feature(Feature::TruncSat)
        .run(&wasm, &wasm)
        .context("wasm-opt failed")?;

    let compressed = out_dir.join("scenes_bg.wasm.br");
    brotli(&wasm, &compressed)?;

    Ok(Sizes {
        cargo: fs::metadata(&built)?.len(),
        optimized: fs::metadata(&wasm)?.len(),
        brotli: fs::metadata(&compressed)?.len(),
    })
}

/// Brotli at maximum quality and window, as the file will be served (`Content-Encoding: br`).
fn brotli(input: &Path, output: &Path) -> Result<()> {
    let mut reader = BufReader::new(File::open(input)?);
    let mut writer = BufWriter::new(File::create(output)?);
    let params = brotli::enc::BrotliEncoderParams {
        quality: 11,
        lgwin: 24,
        ..Default::default()
    };
    brotli::BrotliCompress(&mut reader, &mut writer, &params)?;
    Ok(())
}

/// Where `build-scenes` writes one renderer's module.
pub(crate) fn module_dir(root: &Path, renderer: &str) -> PathBuf {
    // cargo-leptos copies `public/` to the site root, so the app serves it at /scenes/<renderer>/.
    root.join("public").join("scenes").join(renderer)
}

pub(crate) fn workspace_root() -> PathBuf {
    // crates/xtask -> crates -> workspace root
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
