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

## Language acceptance

The Classic Workspace must keep the viewer's selected language and make
every new or reused label in its navigation, workspace controls, and
profile chooser available in each bundled language. The downstream fork
maintains these messages in all 17 standard locale variants, including
the regional English inheritance rules; this is a stricter requirement
than the upstream community-catalogue release cadence.

The initial coverage set contains 50 messages used by the workspace
controls and planned compact profile. Each of the 12 community catalogues
received its 27 missing messages (324 additions). The Rust catalogue test
checks this set in each non-regional catalogue and checks regional English
resolution. Any future workspace feature must extend the coverage set
and translate its new messages in the same commit.

This does not claim that every existing, unrelated viewer window is fully
translated: inherited community catalogues still have gaps. Audit the
remaining workspace screens and dialogs as they enter the test matrix.

### Dutch (nl)

The optional preview at `docs/translations/nl.ftl` contains 68 messages,
including the 50 workspace messages, language-file controls, date
formats and number separators. It can be imported with Aurora's existing
language-file picker (Preferences > Language and updates), with unmatched
messages falling back to English. It is intentionally outside
`crates/aurora-i18n/locales/` and is not yet a bundled language.

Promote Dutch to the 18th bundled variant only after completing the
catalogue, validating all keys and Fluent variables, checking dates,
numbers and plurals, and performing a human language and offline UI
review. Preserve the existing language selection and all other profiles.

## Navigation milestone: optional Classic Workspace

The fifth built-in interface is appended to the existing preset list. It
keeps Aurora's own icons and native command handlers, exposes existing
readable top menu groups and groups day-to-day bottom toolbar commands
for chat, inventory, navigation, camera and building. It uses the classic
bar base but does not activate the existing full-look switch; graphics,
movement, world effects, chat-thumbnail choice and other unrelated
preferences remain untouched. Existing presets and their original
behavior stay intact. The user can choose a different preset, customize
the bars, or undo the selection using Aurora's existing interface editor.

The new profile has no pre-placed side bars, while the editor still offers
them; see the upstream classic side-bar issue #7004 for the reason to
validate them separately. No upstream work is modified.

The profile uses a stable persisted key `classic_workspace`, a native
bundled profile, selectable manually in the existing offline demo. Its
label reuses the already translated workspace message, which the existing
coverage test checks in all 17 bundled language variants. The Dutch preview is deferred at the
user's direction; new UI development continues with the existing bundled
languages. Existing Dutch entries remain available in the importable
preview, but new features are not required to translate to Dutch yet.

No changes are made to inventory/notecard import or export, account storage,
or the grid. The interface uses the existing profile chooser and its undo.

The earlier workspace-only switch has passed formatting, Clippy and its
focused test on the Windows runner. The full regression run is still
required. Each new profile revision requires a fresh complete CI run, plus
visual checks in offline demo mode at narrow and wide sizes before human
validation.

### Native menu priorities

The optional Classic Workspace now prioritizes 15 existing leaf commands in
three of Aurora's native menu groups (Me, Communicate and World). Appearance,
profile, preferences, conversations, chat bar, contacts, friends, nearby
people, groups, gestures, maps, places, teleport history and search are easier
to reach. All other rows retain their native relative order. No commands are
moved between groups and no action handlers, keyboard shortcuts, access
checks or settings of the four original profiles are changed.

The offline egui menu test collects the real native catalogue and checks that
each priority is a valid leaf in its original group, that every row is
preserved, and that no action runs when applying the ordering. The bundled
language test now covers 60 existing labels across all 17 language variants
(including inherited regional English); no catalogue edits or additional
Dutch preview translations are required. The Windows CI and offline visual
validation are still required.

### Tabbed conversations

Selecting Classic Workspace now enables Aurora's existing tabbed
Conversations window for new IMs and groups and turns on its Contacts tab
when docked. This follows Firestorm's default tabbed FSChatWindow and
Contacts placement (latest commit f29f59e), and Alchemy's native IM container
(project release 666ef7bf-Quantum), using only Aurora's existing controls.
Already detached conversations and Contacts, nearby-chat placement, drafts,
message contents, and chat privacy and network preferences are not changed.
Users can still opt back into individual windows or hide Contacts through
Preferences > Chat. The four original presets and the standalone workspace
switch keep the user's conversation-layout choices.

The interface editor's existing load history now records both of these
presentation-only choices, respecting subsequent manual changes. Tests
cover all five presets, undo and redo with non-default values, and real
headless chat frames at two window sizes, including preservation of an
already detached conversation and its unsent draft. Existing Chat options
labels and hints extend the bundled language test to 64 messages (1,088
language/message combinations); Dutch preview translations remain deferred.

## Continuation and handover

See [WORKSPACE_HANDOVER.md](WORKSPACE_HANDOVER.md) for the consolidated
implementation history, current CI evidence, remaining UI work, user
priorities and the exact resume procedure. Update it after each development
batch. The concept image is not stored; the intended interface is described
in text in the handover.
