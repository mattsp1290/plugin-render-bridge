# Changelog

## 0.2.1 (2026-12-31)

Released as commit `b54c246` on `main`. There is no Git tag or crates.io
release; pin the commit with `rev` (see the README).

### Changed

- Depends on plugin-hostkit 0.2.1 (its commit `7751034`), whose
  `PresetManager::load_preset_file` reads the component and controller state from
  a `.vstpreset` file's chunk list. Before, the controller state, metadata and
  chunk list were returned as part of the component state. A damaged VST3 preset
  file is now an error. The bridge's own code is unchanged.

## 0.2.0 (2026-12-20)

Released as commit `f5e9109` on `main`. There is no Git tag or crates.io
release; pin the commit with `rev` (see the README).

### Breaking

- Depends on plugin-hostkit 0.2 (its 0.2.0 commit `2373022`) instead of the
  `v0.1.0` Git tag. The crate re-exports `plugin_hostkit`, so hostkit 0.2's
  changes (non-exhaustive enums, `terminate` behaviour on macOS) reach users
  of this crate too.
- Public enums (`BridgeError`, `Command`, `BitDepth`, `MidiEventKind`,
  `RenderError`, `WavError`) are `#[non_exhaustive]`: matches outside the crate
  need a `_` arm (#7).

### Added

- `BridgeRenderer::shutdown`, which reports whether the child exited cleanly
  (#2).

### Changed

- Lockfile refreshed to drop yanked versions (#5).
- The VST Compatible logo is removed from the repository and package (#8).

### Documentation

- Crate-level docs for docs.rs (#3), crates.io metadata and docs.rs targets
  (#4), and a statement that the 0.x releases support macOS and Linux only (#8).

### CI

- The SDK fixture bridge integration also runs on macOS (#1); checkout v5 (#6).

## 0.1.0

Git tag `v0.1.0` only; not published to crates.io.
