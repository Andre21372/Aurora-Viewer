# Classic workspace development plan

## Goal and boundaries

Provide an optional Aurora workspace for people accustomed to Firestorm's
workflows. Keep Aurora's visual identity, Rust/egui implementation, Vulkan
renderer, existing Legacy and Aurora choices, and individual window controls.
Do not import Firestorm branding, artwork, skins, or interface definitions.
Do not alter grid messages, creator permissions, or account data.

## Source survey

- Aurora: the preferences page in `crates/aurora-viewer/src/ui/options/pages/aurora.rs`
  already groups classic and modern views; the full switch also changes
  world effects and movement/animation settings.
- Aurora: `ui/toolbar/presets.rs` has four bundled layouts; `ui/bars.rs`
  and the toolbar modules share existing actions. `settings/interface_account.rs`
  persists each account's toolbar choices.
- Firestorm: its C++ toolbar controller and XUI menus use commands, enable
  predicates, customizable positioning and separate floaters. Alchemy's C++
  toolbar controller and menus also implement these concepts.
  Aurora already has native equivalents; adapt their behaviour, rather than
  import the XML layouts or C++ implementation.
- Licence: Aurora is GPL-3.0-or-later; Firestorm's toolbar source declares
  LGPL-2.1-only and its repository declares LGPL-2.1. Check individual source
  headers, contributor notices and asset permissions before any future port.
  No external viewer code or assets are included in this change.

## Milestones

1. **Workspace-only switches**: expose classic and modern layouts together
   with the existing full-look controls; keep rendering settings, toolbar
   commands and non-workspace settings. Reuse existing window layout choices.
2. **Navigation and commands**: inventory of commands and shortcuts, compare
   available actions, add missing safe bindings through the existing catalogue
   and menu dispatch; design an original compact, configurable toolbar.
3. **Communications and inventory**: test tabbed chat, friends, groups,
   radar, inventory filters and context actions; preserve permission checks.
4. **World and creation**: maps, camera, movement, build/edit, land and
   photo tools; compare functional workflows and accessibility.
5. **Preferences and profiles**: discoverable workspace controls, per-account
   layout save/restore, keyboard customization and reset. Do not silently
   overwrite user toolbars or change the full-look controls.
6. **Validation**: unit tests, catalogue translations, full workspace lint
   and tests, offline demo screenshots at several window sizes and zoom
   levels. Human validation before a PR; no automatic merge to main.

## First milestone acceptance

- Both workspace-only controls appear in Preferences > Aurora.
- Classic selects existing classic layouts; Aurora selects existing modern
  layouts. The user can subsequently customize each window.
- Existing full-look buttons retain the same assignments and side effects.
- A workspace-only switch retains toolbar commands and selection, graphics,
  movement, look-at, water, animations and chat-name settings.
- Existing settings files remain compatible; no new dependencies or fields.

Run `./scripts/check.ps1` from an isolated worktree. The focused workspace
test is `cargo test --workspace workspace_presets_change_only_workspace_fields`.
In the offline demo, test both switches, open chat, inventory, People, map,
build and camera controls, then verify toolbar commands and graphics
preferences have not changed. Inspect the new controls at narrow window
sizes and in English, French and Japanese. No grid login is required for
this milestone.

## Status

The first milestone is an incremental foundation, not a complete new skin.
Rust compilation, full workspace tests, demo screenshots and human validation
are pending until a configured build environment is available.

## Branch-local validation

The downstream branch has its own `.github/workflows/classic-workspace-validation.yml`
workflow, separate from the upstream CI and limited to pushes to
`feature/firestorm-ui` in this fork. It runs on a GitHub-hosted Windows runner,
with read-only repository access, and uses the pinned Rust toolchain. It
runs formatting, workspace Clippy, the focused workspace switches test and
the complete workspace test suite. It neither releases nor deploys nor
changes the default branch.

The fork must have Actions enabled for the workflow to run. Inspect the
actual workflow run and its logs before recording any test as successful.
A green run still requires offline demo screenshots and human validation
before a pull request.

### Dependency caching

The fork reuses Aurora's existing Rust cache composite actions with the
dedicated family `classic-workspace-ci`. The cache holds Cargo registry
and Git dependency data and compiled third-party dependencies. Its key
includes the runner OS, architecture, exact compiler version and manifest
hash, including `Cargo.lock`. Workspace outputs are removed by the
upstream save helper; the viewer's own code still builds and all checks
still run on a cache hit.

Restore happens after toolchain installation; save runs only after a
successful regression test on a cache miss. Cache operations are
best-effort and capped at ten minutes per step: they cannot turn a test
failure into a pass. The initial successful run populates the cache.
Later source-only changes can restore it while the Rust toolchain and
dependency manifests stay the same. A push queues behind an active
validation instead of cancelling it, so that the active run can finish.
