//! Offline note rendering for VST3 instruments, with a crash-isolated child
//! process. Native hosting comes from [`plugin_hostkit`] (re-exported).
//!
//! ```text
//! Host application
//!   BridgeRenderer ── JSON lines over stdin/stdout ── plugin-renderer child
//!        │                                             │
//!        └── reads rendered WAV                 plugin-hostkit / instrument
//!                                                    └── writes WAV
//! ```
//!
//! [`bridge::BridgeRenderer`] spawns the child, renders notes to WAV files and
//! survives plugin crashes: a crash surfaces as
//! [`bridge::BridgeError::ProcessCrashed`], after which
//! [`respawn`](bridge::BridgeRenderer::respawn) starts a fresh child with the
//! same settings (reapply preset state afterwards; it is not preserved). Use
//! [`shutdown`](bridge::BridgeRenderer::shutdown) to learn whether the plugin
//! closed cleanly. For trusted, in-process rendering, use
//! [`vst_adapter::VstProcessor`] with [`render::render_note`], or implement
//! [`render::AudioProcessor`]; native faults there end the process.
//!
//! The 0.x releases support macOS and Linux, which CI tests (Linux needs
//! `libx11-dev`); Windows is not supported. Rust 1.93 or newer. The `testing` feature exposes mock
//! processors and audio assertions for tests.
//!
//! # Shipping the child
//!
//! Cargo does not build a dependency's binary targets, so add a binary target
//! named `plugin-renderer` to your application whose `main` makes this one
//! call. Ship it beside your executable and locate it with
//! [`bridge::find_renderer_bin`] (which checks the executable's directory and
//! its parent), or pass any other path to [`bridge::BridgeRenderer::spawn`]:
//!
//! ```no_run
//! plugin_render_bridge::renderer_child_main();
//! ```
//!
//! # Rendering a note
//!
//! ```no_run
//! use plugin_render_bridge::{
//!     RenderSettings,
//!     bridge::{BridgeRenderer, find_renderer_bin},
//! };
//! use std::path::Path;
//!
//! let settings = RenderSettings::default();
//! let mut renderer = BridgeRenderer::spawn(
//!     &find_renderer_bin()?,
//!     Path::new("/path/to/plugin-binary"),
//!     settings.sample_rate,
//!     settings.buffer_size,
//!     settings.tempo_bpm,
//! )?;
//! renderer.render_to_file(60, 127, Path::new("note.wav"), &settings)?;
//! # Ok::<(), plugin_render_bridge::bridge::BridgeError>(())
//! ```
//!
//! The child protocol, deadlines and platform notes are described in the
//! [README](https://github.com/mattsp1290/plugin-render-bridge#readme).

use std::path::PathBuf;

pub mod bridge;
pub mod bridge_protocol;
/// Find a sibling binary (same directory as current exe, or parent directory
/// for test binaries in `target/debug/deps/`). Returns `None` if not found.
pub fn find_sibling_binary(name: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?;

    // Same directory as current exe (production layout)
    let candidate = exe_dir.join(name);
    if candidate.exists() {
        return Some(candidate);
    }

    // Parent directory (test binaries in target/debug/deps/,
    // sibling binary in target/debug/)
    if let Some(parent) = exe_dir.parent() {
        let candidate = parent.join(name);
        if candidate.exists() {
            return Some(candidate);
        }
    }

    #[cfg(target_os = "windows")]
    {
        let with_ext = exe_dir.join(format!("{name}.exe"));
        if with_ext.exists() {
            return Some(with_ext);
        }
        if let Some(parent) = exe_dir.parent() {
            let with_ext = parent.join(format!("{name}.exe"));
            if with_ext.exists() {
                return Some(with_ext);
            }
        }
    }

    None
}
pub mod buffer;
pub mod child;
pub mod config;
pub mod effect_chain;
pub mod midi;
pub mod pool;
pub mod render;
pub mod vst_adapter;
pub mod wav;
pub use child::renderer_child_main;
pub use config::{BitDepth, RenderSettings};
pub use plugin_hostkit;
#[cfg(feature = "testing")]
pub mod testing;
