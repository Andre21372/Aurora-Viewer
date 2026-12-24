# Firestorm UI — downstream development handover

Snapshot date: 2026-12-25 (Europe/Amsterdam).

This is the authoritative continuation checklist for the optional Firestorm UI
of the Aurora Viewer fork. Read this file, [WORKSPACE_MODE_PLAN.md](WORKSPACE_MODE_PLAN.md),
[AGENTS.md](AGENTS.md), and [ARCHITECTURE.md](ARCHITECTURE.md) before resuming.
The handover is documentation only; the most recent implementation commit is
recorded below. Always re-check the live branch and CI before doing work.

## Repository, ownership and boundaries

- Repository: [Andre21372/Aurora-Viewer](https://github.com/Andre21372/Aurora-Viewer).
- Upstream: [Aurora-Viewer/Aurora-Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer).
- Development branch: [feature/firestorm-ui](https://github.com/Andre21372/Aurora-Viewer/tree/feature/firestorm-ui).
- Main at the snapshot: `fe37dfe649b4deb862c227ed908b9f91a58275ef` (unchanged by the feature work).
- Last implementation commit: `3d8a4765bd5da19f3aa9d1efb5e39af68f5355d8` (eight commits ahead of main).
- Keep all changes on the feature branch, maintain upstream compatibility and
  preserve all existing Aurora/Legacy functionality. Do not merge to main,
  create a release or open a viewer-changing PR before full validation and
  human approval.
- The intended product name in discussion is **Firestorm UI**: an optional
  Aurora interface with familiar workflows, not the official Firestorm
  Viewer and not an exact reproduction of its interface. Retain Aurora's
  design, own assets and native Rust/egui commands.
- The user prioritizes UI development with the 17 existing bundled language
  variants. Dutch is explicitly deferred. Do not expand the Dutch preview,
  bundle it, or create a separate translation branch during this phase.
- Follow the upstream agent instructions: English committed material, user
  communication in Dutch, offline demo only, no grid connection, credentials,
  account data or network/protocol changes. Do not touch another agent's
  work; report unrelated upstream failures.
- Work from the current branch head using a fresh isolated worktree or
  compare-and-set GitHub ref update. Do not force-push.

## Mandatory GitHub recording rule

The user requires **every future development change to be recorded in GitHub**.
This is a standing project instruction across chats and development rounds.

- Commit and push all intentional implementation, test, workflow, design and
  documentation changes to `feature/firestorm-ui` in reviewable commits.
  No completed change may exist only in a chat, a local scratch workspace or
  an unpushed commit.
- With every development round, update this handover and the development plan
  as appropriate. Record the change, rationale, affected files or commit,
  validation performed, actual results (including pending or failed checks),
  any risks or unresolved issues and the next step. Include the relevant
  GitHub Actions run links and the implementation commit being tested.
- When a pending validation finishes, record its actual outcome on the next
  status/development round. Do not mark anything as successful without
  evidence. For documentation-only updates, avoid needlessly superseding
  active implementation CI. Keep a chronological, traceable history.
- Verify the pushed feature-branch head and that `main` is unchanged. If
  GitHub access or a push is blocked, report the exact blocker and clearly
  state which changes have not been published; do not claim completion.
- Preserve the existing no-secrets, no-grid, no-account-data, no-force-push
  and no-automatic-merge/release boundaries. Record relevant decisions and
  findings in text; do not store secrets, private data, or the omitted
  concept image.

## Reference survey and licensing

The source survey and licence notes are in the development plan. Aurora is
GPL-3.0-or-later; the reviewed Firestorm toolbar sources declare LGPL-2.1-only.
Check individual headers, contributor notices and asset licences before
future ports. No external viewer code, branding, skin or artwork was copied
into these downstream changes. The implementation uses native Aurora actions.
References reviewed include Firestorm commit
`f29f59e92b18f7db0a95476e41a98a20432215d0` and Alchemy's
`Alchemy_Project#666ef7bf-Quantum` project release; re-check current
references before implementing new behavior. Upstream documentation governs
the choice of reference viewers.

## Implementation completed to date

“Implemented” means pushed source code, not necessarily validated by the
latest full CI or tested by a human.

| Commit | Change |
| --- | --- |
| [`568e520`](https://github.com/Andre21372/Aurora-Viewer/commit/568e520a2ed9625f402823c533993f8c9a190288) | Add workspace-only classic and modern layout switches |
| [`f0a8388`](https://github.com/Andre21372/Aurora-Viewer/commit/f0a8388f9636a0c39ed4cb34c2ab67489e3a801a) | Add branch-local workspace regression workflow |
| [`d53a77a`](https://github.com/Andre21372/Aurora-Viewer/commit/d53a77a59702cf6a7f6508f9ba40d4eafb6ea76d) | Format the workspace preservation test |
| [`a79adc9`](https://github.com/Andre21372/Aurora-Viewer/commit/a79adc940ead0c783bb0fb8cf82f6ea4692d8825) | ci: cache classic workspace Rust dependencies |
| [`31a6fd0`](https://github.com/Andre21372/Aurora-Viewer/commit/31a6fd0a5b2ff832759f7985d69fb5e482a44e53) | i18n: localize Classic Workspace across bundled languages |
| [`3b2c67a`](https://github.com/Andre21372/Aurora-Viewer/commit/3b2c67add249814a299ee0df15e116577cd9f78b) | feat: add opt-in Classic Workspace toolbar preset |
| [`a88dc8d`](https://github.com/Andre21372/Aurora-Viewer/commit/a88dc8df244acc511a82a10a3d627c9191d5f11e) | feat: prioritize native Classic Workspace menus |
| [`3d8a476`](https://github.com/Andre21372/Aurora-Viewer/commit/3d8a4765bd5da19f3aa9d1efb5e39af68f5355d8) | feat: default Firestorm-style workspace to tabbed conversations |

1. **Workspace-only switches** — Preferences > Aurora adds classic and modern
   workspace-only controls using the existing individual UI styles. They
   preserve existing toolbar choices and non-workspace rendering, movement,
   privacy and animation preferences. Original full-look switches are intact.
   See `crates/aurora-viewer/src/ui/options.rs` and
   `crates/aurora-viewer/src/ui/options/pages/aurora.rs`.
2. **Optional fifth interface preset** — `Preset::ClassicWorkspace` in
   `crates/aurora-viewer/src/ui/toolbar/presets.rs` uses the independently
   bundled `crates/aurora-viewer/assets/toolbar/classic-workspace.json` with
   classic bars, native Aurora commands, and no pre-placed side bars.
   The four original presets and their full-look behavior remain unchanged.
   Profile selection uses a stable persisted key `classic_workspace`, native
   selection baseline, editor customization and existing undo/redo.
3. **Menu priorities** — 15 native leaf actions are placed first within Me,
   Communicate and World, preserving every remaining row's relative order,
   access checks, action handlers, shortcuts and original group membership.
   See `classic-workspace.json` and `ui/toolbar/commands_tests.rs`.
4. **Tabbed conversations** — selecting the optional profile switches new IMs
   and group chats to the built-in tabbed window and enables the existing
   Contacts tab when docked. It does not re-dock existing detached sessions
   or Contacts, change nearby-chat placement, drafts, content or privacy
   prefs. The existing settings allow users to opt back out. The original
   four presets and independent workspace-only switches retain the user's
   conversation layout preferences. Undo/redo tracks both new choices and
   preserves later manual changes. Tests use synthetic offline chat fixtures.
5. **Language coverage** — initial 50 profile keys were audited for 17 bundled
   variants. Added 324 missing community-catalogue translations (27 for each
   of 12 languages); initial workspace keys were also added in the core
   catalogues. Menu priorities and chat settings expand the static audit to
   64 messages × 17 variants = 1,088 key/fallback combinations. The Rust
   catalogue tests check the relevant locale keys and actual lookup.
   Regional English (en-GB and en-AU) inherits canonical English as designed.
   This does not claim that every unrelated Aurora window is fully translated.
   The 68-entry Dutch import-preview at `docs/translations/nl.ftl` is valid
   conceptually but is NOT a bundled eighteenth language; leave it alone.
6. **CI and cache** — added fork-local Windows workflow
   `.github/workflows/classic-workspace-validation.yml`, scoped to
   `feature/firestorm-ui`. It restores the upstream Rust dependency cache
   with the separate `classic-workspace-ci` family, validates all workspace
   code, and saves dependencies only following a successful cache-miss run.
   No release, deploy, credentials or repository writes. Cache hit performance
   has not yet been verified. Active validations are not cancelled by new
   pushes; the newest pending push supersedes older pending runs.

## Visible naming

The initial code calls the profile Classic Workspace; it currently reuses
`ui-options-aurora-workspace-classic-only` for its visible label. The user
asked why it was not named Firestorm UI. The intended visible name is
**Firestorm UI**; making this change is a pending task, not already
implemented. Keep the existing persisted key `classic_workspace` and enum
identity to avoid breaking saved selections. Give it a distinct localizable
label and verify all bundled language variants without enabling Dutch.
The standalone Classic workspace-only switch should keep its own meaning.

## UI concept and proposed target

The user was shown a mock-up, not a running viewer screenshot. The image is
intentionally omitted from the repository at the user's request; the textual
concept is preserved here. Exact positions, colours and labels are proposals
that need human/visual review.

- Main viewport: preserve a large, uninterrupted 3D view.
- Top: compact menu and navigation/status controls (Me, Communicate, World,
  Build, Contents, Help), discoverable optional interface selector, location,
  time, media/audio, notifications.
- Bottom: a compact configurable command bar, grouped into chat/conversations/
  people/speak; inventory/appearance/AO; search/places/minimap/world map;
  camera/snapshot/movement/build/edit/quick preferences/preferences.
  Current profile uses icons-only; optional readable captions and responsive
  behavior need validation and design choices.
- Floating windows: Conversations (Contacts, Nearby, individual IMs, groups)
  initially proposed bottom-left; Inventory below Minimap on right; compact
  Camera controls on left. These are illustrative defaults, not fixed
  positions, and do not imply automatically opening windows or changing
  saved user placement. Keep windows movable, resizable and detachable.
- Visual style: dark graphite, subtle cyan/violet Aurora accents, thin
  borders, consistent readable native controls, no copied Firestorm artwork.
  Preserve existing user-selected colours, opacity, accessibility and scaling.

## Current validation — verified at the snapshot

| Check | Evidence / result |
| --- | --- |
| First workspace-only implementation formatting | Passed on [run 51680143984](https://github.com/Andre21372/Aurora-Viewer/actions/runs/51680143984), job 159753329305, code `d53a77a` |
| First workspace-only implementation Clippy | Passed on that same run |
| Focused workspace-only layout preservation test | Passed on that same run |
| First full workspace regression | In progress on that run at the snapshot; not yet green |
| Profile structure, native menu priority IDs and language keys/fallbacks | Static checks passed in the orchestration environment (64 × 17 = 1,088 language checks on latest implementation). This was not a Rust execution or a full runtime translation review. |
| Latest profile/menu/chat Rust tests, full CI and cache validation | [Run 51685517268](https://github.com/Andre21372/Aurora-Viewer/actions/runs/51685517268) pending at the snapshot, head `3d8a476`; includes earlier feature commits. An older queued run 51684840888 was cancelled when superseded, not a test failure. |
| Offline visual demo | Not performed on the latest implementation |
| Human usability validation / installable beta | Not performed / not built |
| Main preservation | Verified unchanged at `fe37dfe649b4deb862c227ed908b9f91a58275ef` |

No Rust toolchain was available in the orchestration environment; do not
mistake static checks, written tests, or a queue status for a green build.
The source plan is updated incrementally; this table supersedes earlier
historical pending statements. Refresh it before the next implementation
batch. The handover is a docs-only commit and skips CI to preserve the
already queued validation of the identical implementation.

### Test entry points

Run in a configured isolated worktree using Aurora's pinned Rust toolchain
and Windows CI instructions. No grid login is required.

```text
cargo fmt --all -- --check
cargo clippy --profile ci --workspace --all-targets --locked -- -D warnings
cargo test --profile ci --workspace --locked workspace_presets_change_only_workspace_fields
cargo test --profile ci --workspace --locked classic_workspace
cargo test --profile ci --workspace --locked
```

Also use `./scripts/check.ps1` per upstream guidance. Relevant tests:

- `workspace_presets_change_only_workspace_fields`
- `presets_apply_the_shared_look_and_keep_non_interface_preferences`
- `classic_workspace_keeps_world_and_personal_preferences`
- `classic_workspace_prioritizes_its_own_native_menu_entries`
- `classic_workspace_chat_layout_undo_redo_respects_manual_choices`
- `a_load_takes_back_every_preference_it_wrote`
- `classic_workspace_opens_new_chats_in_tabs_and_keeps_detached_windows`
- `classic_workspace_messages_exist_in_every_bundled_language`
- `dutch_preview_has_valid_workspace_messages_and_canonical_variables`

Offline visual review: use the existing demo mode and manually select the
optional preset in the interface chooser (the automatic demo shortcut for
this new preset is not yet implemented). Verify window styles, toggles, layout
persistence, usable narrow and wide layouts, all commands, no unintended
settings changes and no interference with Aurora/Legacy. Capture real
screenshots only after the viewer builds. Never connect to a grid.

## Remaining development roadmap

| Phase | Status | Work / acceptance criteria |
| --- | --- | --- |
| Source comparison and licence survey | Done (initial) | Re-check relevant Firestorm and Alchemy reference sources before new work. |
| Separate branch and implementation plan | Done | Preserve main, upstream instructions, existing APIs and data. |
| Workspace-only mode and preset | Implemented, validation pending | Verify profile switching, persistence and undo/redo; give optional profile the distinct visible Firestorm UI label while preserving saved key. |
| Navigation and menus | Partial | Finish audit of menu groups, toolbar availability, tooltips, shortcuts, accessible text/icon modes and responsive command overflow; validate each command stays native and permission-aware. No fixed sidebar by default until the upstream classic side-bar issue (#7004) is addressed/validated. |
| Chat, conversations and People | Partial | Validate tabbed and detached chat, nearby chat, IMs and groups, friends/contacts, nearby people/radar, context actions, keyboard focus, unread marks, drafts and resizing. Do not change message behavior, privacy or network. |
| Inventory and avatar management | Next major UI area | Audit existing classic/modern inventory: tree/folders, filtering, search, recent/worn items, context menus and permission-gated actions; validate Appearance, outfits and AO. Reuse native controls. Do not touch account data or upload/delete behavior. |
| Floater layout and positioning | Planned | Determine original default placements for still-unplaced windows, preserve saved positions/geometry, support resizing/docking/undocking/reset, constrain windows at narrow and wide sizes, and avoid changes to original profiles. |
| World navigation and camera | Planned | Validate map/minimap, Places, teleport history, camera/movement/snapshot, navigation/status and settings through native UI. Offline only; no actual teleport/grid connection. |
| Build and edit | Planned | Audit existing classic tool windows, selection, object edits, land tools, context controls, preferences and permission enforcement. Offline fixtures; no grid mutations. |
| Appearance and accessibility | Planned | Refine the independent Aurora palette/layout guided by textual concept, not copied skins. Verify fonts, DPI/scaling, keyboard focus/shortcuts, icon/text readability, contrast, thin screen layouts and translations. |
| Personalization | Planned | Validate per-profile identity, toolbar customization, saved window placement, reset, undo/redo, and switching between profiles without silent loss of user settings. Preserve existing account storage behavior. |
| Regression and demo validation | Pending | All focused/complete tests and Clippy/format pass at feature implementation head; review cache hit, then real offline demo screenshots across representative resolutions/scales/languages. Document findings and fixes. |
| Beta package and human validation | Planned | Build an installable test version from featurebranch after green tests; do not publish or merge automatically. Human tests usability and any grid behavior. Record feedback, fixes and final regression before any PR/release decision. |

## Resume procedure / next action

1. Check the current head of `feature/firestorm-ui`, main, and upstream
   changes; read this document and relevant repository instructions.
2. Check run 51680143984 and the latest implementation validation
   51685517268 (or a newer run for the same/later implementation). Inspect job
   steps/logs; if tests fail, fix only this feature's defects. Re-run relevant
   tests and full regression; do not assume success or unnecessarily
   supersede an active/pending implementation validation. Verify cache on a
   later successful run.
3. With the baseline green, implement the visible Firestorm UI label and
   finish the inventory/floater design audit using existing safe interfaces.
   Continue one reviewable feature batch at a time; add tests, inspect diffs,
   publish only to the feature branch, and update this handover and the plan.
4. Preserve all bundled languages; defer Dutch. Keep original profiles, real
   user settings, creator permissions, identity and main unchanged. Do not
   rework unrelated upstream code.
5. After complete CI, build and show real offline screenshots; request human
   review before any viewer-changing PR. No automatic release/merge.

### Ready-to-use continuation request

> Resume the Firestorm UI development in Andre21372/Aurora-Viewer on
> feature/firestorm-ui. Read WORKSPACE_HANDOVER.md, WORKSPACE_MODE_PLAN.md,
> AGENTS.md and ARCHITECTURE.md first. Verify live state and the latest
> GitHub Actions results. Fix feature-specific failures before proceeding.
> Keep main and other interface modes untouched. Focus on the visible
> Firestorm UI name, inventory and window placement next, continue with
> existing 17 locale variants, and defer Dutch. Perform focused tests and
> full regression; keep updates, decisions and pending items in the
> repository. Offline demo only, no account/grid data or automatic merge.
