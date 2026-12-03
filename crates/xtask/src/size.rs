//! `cargo xtask size-check`: fails when a scene module is over the size budget (AC-001-6).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::scenes::{RENDERERS, module_dir, workspace_root};

/// NFR-001: a lesson's 3D payload must be *under* 8 MB compressed. Read strictly: fewer than
/// 8,000,000 bytes after Brotli. A constant, not configuration, so it cannot be loosened quietly.
pub const BUDGET_BYTES: u64 = 8_000_000;

/// A module that is not under the budget.
#[derive(Debug, PartialEq, Eq)]
pub struct OverBudget {
    pub bytes: u64,
    pub budget: u64,
}

/// Passes when `bytes` is under `budget`.
pub fn check(bytes: u64, budget: u64) -> Result<(), OverBudget> {
    if bytes < budget {
        Ok(())
    } else {
        Err(OverBudget { bytes, budget })
    }
}

pub fn run() -> Result<()> {
    run_in(&workspace_root(), BUDGET_BYTES)
}

/// Checks every renderer's Brotli module under `root`, prints its size, and fails if any is over.
fn run_in(root: &Path, budget: u64) -> Result<()> {
    let mut over = Vec::new();
    for renderer in RENDERERS {
        let path = module_dir(root, renderer).join("scenes_bg.wasm.br");
        let bytes = fs::metadata(&path)
            .with_context(|| {
                format!(
                    "{} missing; run `cargo xtask build-scenes` first",
                    path.display()
                )
            })?
            .len();
        let verdict = match check(bytes, budget) {
            Ok(()) => "ok",
            Err(_) => {
                over.push(renderer);
                "OVER BUDGET"
            }
        };
        println!(
            "{renderer}: {bytes} bytes of {budget} ({:.1} %) {verdict}",
            100.0 * bytes as f64 / budget as f64
        );
    }
    if !over.is_empty() {
        bail!(
            "scene modules over the {budget}-byte budget: {}",
            over.join(", ")
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    /// AC-001-6: one byte over the budget fails.
    #[test]
    fn over_budget_fails() {
        assert_eq!(
            check(BUDGET_BYTES + 1, BUDGET_BYTES),
            Err(OverBudget {
                bytes: BUDGET_BYTES + 1,
                budget: BUDGET_BYTES
            })
        );
    }

    /// AC-001-6: "under 8 MB" means exactly 8 MB fails too.
    #[test]
    fn at_budget_fails() {
        assert!(check(BUDGET_BYTES, BUDGET_BYTES).is_err());
    }

    /// AC-001-6: one byte under the budget passes.
    #[test]
    fn under_budget_passes() {
        assert_eq!(check(BUDGET_BYTES - 1, BUDGET_BYTES), Ok(()));
    }

    /// Writes empty (sparse) files of the given sizes where build-scenes would put the modules.
    fn fake_modules(sizes: [u64; 2]) -> std::path::PathBuf {
        // nextest runs each test in its own process, so the process id keeps directories apart.
        let root = std::env::temp_dir().join(format!("xtask-size-{}", std::process::id()));
        for (renderer, size) in RENDERERS.into_iter().zip(sizes) {
            let dir = module_dir(&root, renderer);
            fs::create_dir_all(&dir).unwrap();
            File::create(dir.join("scenes_bg.wasm.br"))
                .unwrap()
                .set_len(size)
                .unwrap();
        }
        root
    }

    /// AC-001-6: the command fails when any renderer's module is over budget.
    #[test]
    fn size_check_fails_when_one_module_is_over() {
        let root = fake_modules([1_000, BUDGET_BYTES + 1]);
        let result = run_in(&root, BUDGET_BYTES);
        fs::remove_dir_all(&root).unwrap();

        let message = result.unwrap_err().to_string();
        assert!(message.contains(RENDERERS[1]), "{message}");
    }

    /// AC-001-6: the command passes when every module is under budget.
    #[test]
    fn size_check_passes_when_all_modules_are_under() {
        let root = fake_modules([1_000, BUDGET_BYTES - 1]);
        let result = run_in(&root, BUDGET_BYTES);
        fs::remove_dir_all(&root).unwrap();

        assert!(result.is_ok(), "{result:?}");
    }
}
