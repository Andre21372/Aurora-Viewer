// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   newview/llviewermenufile.cpp
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the Aurora Viewer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! User-requested layouts over the shared toolbar and interface-look settings.
//! The traditional command order follows skins/default/toolbars.xml and the
//! native upload types follow indra/newview/llviewermenufile.cpp.

use std::sync::LazyLock;

use super::ToolbarSettings;
use crate::{settings::Settings, ui::skin::Layout};

// The four upstream interfaces are the human's saved layouts (2026-11-26), in the
// interface notecard format, validated by the preset and profile tests. Keep
// captions live through the catalogue, rather than freezing an export's
// locale. The Aurora Builder interface is gone with them.
static AURORA: LazyLock<ToolbarSettings> = LazyLock::new(|| bundled(include_str!("../../../assets/toolbar/aurora.json")));
static OLD_SCHOOL: LazyLock<ToolbarSettings> = LazyLock::new(|| bundled(include_str!("../../../assets/toolbar/aurora-old-school.json")));
static PHOTOGRAPHER: LazyLock<ToolbarSettings> =
    LazyLock::new(|| bundled(include_str!("../../../assets/toolbar/aurora-photographer.json")));
static LEGACY: LazyLock<ToolbarSettings> = LazyLock::new(|| bundled(include_str!("../../../assets/toolbar/legacy.json")));
// An optional downstream workspace: an original arrangement of native Aurora
// commands, with a bottom-first workflow and no pre-placed side bars.
static CLASSIC_WORKSPACE: LazyLock<ToolbarSettings> =
    LazyLock::new(|| bundled(include_str!("../../../assets/toolbar/classic-workspace.json")));

fn bundled(text: &str) -> ToolbarSettings {
    let mut toolbar = super::profile::read(text)
        .expect("bundled toolbar preset must be a valid interface profile")
        .toolbar;
    toolbar.migrate_interfaces();
    toolbar
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    Light,
    OldSchool,
    Photographer,
    Legacy,
    ClassicWorkspace,
}

impl Preset {
    pub const ALL: [Self; 5] = [Self::Light, Self::OldSchool, Self::Photographer, Self::Legacy, Self::ClassicWorkspace];

    /// The bar base also belongs to the saved selection and portable profile.
    pub fn uses_islands(self) -> bool {
        !matches!(self, Self::Legacy | Self::ClassicWorkspace)
    }

    pub fn label(self) -> &'static str {
        aurora_i18n::text(match self {
            Self::Light => "toolbar-preset-light",
            Self::OldSchool => "toolbar-preset-old-school",
            Self::Photographer => "toolbar-preset-photographer",
            Self::Legacy => "toolbar-preset-legacy",
            // Reuse the workspace label already translated in all bundled locales.
            Self::ClassicWorkspace => "ui-options-aurora-workspace-classic-only",
        })
    }

    /// Its key in `ToolbarSettings::hidden_interfaces` and in its button's
    /// command in an Interfaces block (`drawers::INTERFACES`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::OldSchool => "old_school",
            Self::Photographer => "photographer",
            Self::Legacy => "legacy",
            Self::ClassicWorkspace => "classic_workspace",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.key() == key)
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Light => "sparkles-filled",
            Self::OldSchool => "layout-align-bottom-filled",
            Self::Photographer => "camera-filled",
            Self::Legacy => "layout-grid-filled",
            Self::ClassicWorkspace => "layout-bottombar-filled",
        }
    }

    /// The same for every skin: the bundled layouts name their bars' buttons.
    pub fn layout(self, _skin: &Layout) -> ToolbarSettings {
        match self {
            Self::Light => AURORA.clone(),
            Self::OldSchool => OLD_SCHOOL.clone(),
            Self::Photographer => PHOTOGRAPHER.clone(),
            Self::Legacy => LEGACY.clone(),
            Self::ClassicWorkspace => CLASSIC_WORKSPACE.clone(),
        }
    }

    /// The four original presets retain their full-look behavior. The optional
    /// workspace changes window layouts only; it must not change world effects,
    /// movement, graphics or privacy choices.
    fn apply_look(self, settings: &mut Settings) {
        use crate::ui::options::{Look, set_look, set_workspace};
        let look = if self.uses_islands() { Look::Aurora } else { Look::Legacy };
        if self == Self::ClassicWorkspace {
            set_workspace(settings, look);
            // Firestorm's tabbed FSChatWindow and Alchemy's IM container:
            // open new conversations together, without redocking windows
            // the user has already detached or changing chat contents.
            settings.conversations_own_windows = false;
            settings.show_contacts_tab = true;
        } else {
            set_look(settings, look);
        }
    }

    /// The interface lock never stops a change of interface (human request,
    /// 2026-11-26): the new one keeps it (`keep_interface_choices`).
    pub fn apply(self, settings: &mut Settings, skin: &Layout) -> bool {
        self.apply_look(settings);
        let mut toolbar = self.layout(skin);
        toolbar.keep_interface_choices(settings.toolbar.as_ref());
        settings.toolbar = Some(toolbar);
        settings.toolbar_selection = Some(super::selection::Selection::builtin(self, skin));
        if self != Self::ClassicWorkspace {
            settings.show_bug_report = true;
            settings.chat_thumbnails = crate::settings::ChatThumbnails::TopRight;
        }
        true
    }
}

pub const IMPORTS: [(&str, crate::imports::Choice); 6] = [
    ("import_texture", crate::imports::Choice::Texture),
    ("import_sound", crate::imports::Choice::Sound),
    ("import_animation", crate::imports::Choice::Animation),
    ("import_material", crate::imports::Choice::Material),
    ("import_mesh", crate::imports::Choice::Mesh),
    ("import_local", crate::imports::Choice::Local),
];

pub fn import_choice(command: &str) -> Option<crate::imports::Choice> {
    IMPORTS.iter().find(|(id, _)| *id == command).map(|(_, choice)| *choice)
}

pub fn demo_mode(mode: &str) -> Option<Preset> {
    match mode.trim_end_matches("-edit").trim_end_matches("-advanced") {
        "preset-light" => Some(Preset::Light),
        "preset-old-school" => Some(Preset::OldSchool),
        "preset-photographer" => Some(Preset::Photographer),
        "preset-legacy" => Some(Preset::Legacy),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        settings::{ChatStyle, ChatThumbnails},
        ui::{
            Panels, bars,
            toolbar::{Bar, catalogue, catalogue_view, drawers, profile},
        },
    };

    #[test]
    fn presets_apply_the_shared_look_and_keep_non_interface_preferences() {
        for preset in Preset::ALL {
            assert!(crate::ui::icons::embedded(preset.icon()));
            let mut settings = Settings {
                draw_distance: 222.0,
                language: "ja".into(),
                chat_thumbnails: ChatThumbnails::Off,
                show_bug_report: false,
                conversations_own_windows: true,
                show_contacts_tab: false,
                ..Default::default()
            };
            assert!(preset.apply(&mut settings, &Layout::default()));
            assert_eq!(settings.classic_bars, !preset.uses_islands());
            assert_eq!(settings.classic_inventory, !preset.uses_islands());
            assert_eq!(
                settings.chat_style,
                if preset.uses_islands() {
                    ChatStyle::Aurora
                } else {
                    ChatStyle::Legacy
                }
            );
            assert_eq!(settings.draw_distance, 222.0);
            assert_eq!(settings.language, "ja");
            if preset == Preset::ClassicWorkspace {
                assert_eq!(settings.chat_thumbnails, ChatThumbnails::Off);
                assert!(!settings.show_bug_report);
                assert!(!settings.conversations_own_windows);
                assert!(settings.show_contacts_tab);
            } else {
                assert_eq!(settings.chat_thumbnails, ChatThumbnails::TopRight);
                assert!(settings.show_bug_report);
                assert!(settings.conversations_own_windows);
                assert!(!settings.show_contacts_tab);
            }
            let toolbar = settings.toolbar.as_ref().expect("preset layout");
            // every interface reaches the others through its Interfaces block
            assert!(toolbar.drawers.contains_key(drawers::INTERFACES), "{preset:?}");
            assert!(toolbar.placed(drawers::INTERFACES, &Layout::default()), "{preset:?}");
            if preset == Preset::Legacy {
                let top: Vec<_> = toolbar.top.iter().map(|button| button.command.as_str()).collect();
                assert_eq!(
                    top[..3],
                    ["aurora_menu", "report_bug", drawers::INTERFACES],
                    "the Interfaces block right of Report a bug"
                );
            }
            let all = Bar::ALL
                .into_iter()
                .flat_map(|bar| toolbar.bar(bar, &Layout::default()).to_vec())
                .collect::<Vec<_>>();
            let commands = all.iter().map(|button| &button.command).collect::<std::collections::HashSet<_>>();
            assert_eq!(all.len(), commands.len(), "no duplicate commands in {preset:?}");
            let restored: ToolbarSettings = serde_json::from_str(&serde_json::to_string(toolbar).expect("save")).expect("load");
            assert_eq!(&restored, toolbar);
        }
        let mut settings = Settings {
            toolbar: Some(ToolbarSettings {
                locked: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        // the lock never stops a change of interface, which keeps it (human
        // request, 2026-11-26)
        assert!(Preset::Legacy.apply(&mut settings, &Layout::default()));
        assert!(settings.classic_bars);
        let toolbar = settings.toolbar.as_ref().expect("the Legacy layout");
        assert!(toolbar.locked, "still locked");
        assert_eq!(toolbar.left, Preset::Legacy.layout(&Layout::default()).left);
    }

    /// An interface changes the interface only, never the colors, opacities
    /// or color vision aid chosen by the user (reported 2026-12-01).
    #[test]
    fn no_interface_touches_the_chosen_colors() {
        let mut chosen = Settings::default();
        chosen.interface_colors.accent = Some([1, 2, 3, 255]);
        chosen.interface_colors.surface = Some([4, 5, 6, 255]);
        chosen.interface_colors.text = Some([7, 8, 9, 255]);
        chosen.interface_colors.teal = Some([13, 14, 15, 255]);
        chosen.colors.chat_direct = [10, 11, 12, 255];
        chosen.color_blindness_strength = 0.5;
        chosen.window_opacity_active = 0.5;
        chosen.bar_opacity = 0.5;
        chosen.menu_opacity = 0.5;
        let kept = |s: &Settings| {
            serde_json::json!([
                s.interface_colors,
                s.colors,
                s.color_blindness,
                s.color_blindness_strength,
                s.window_opacity_active,
                s.window_opacity_inactive,
                s.bar_opacity,
                s.menu_opacity,
            ])
        };
        let mut settings = chosen.clone();
        for preset in Preset::ALL.into_iter().chain(Preset::ALL) {
            assert!(preset.apply(&mut settings, &Layout::default()));
            assert_eq!(kept(&settings), kept(&chosen), "{preset:?}");
        }
    }

    /// The four original interfaces are the human's saved layouts (2026-11-26)
    /// on their own base, with personal interfaces left out. The separate
    /// downstream Classic Workspace is added last; Aurora Builder stays removed.
    #[test]
    fn the_built_in_interfaces_are_the_bundled_saved_layouts() {
        let files = [
            (Preset::Light, include_str!("../../../assets/toolbar/aurora.json")),
            (Preset::OldSchool, include_str!("../../../assets/toolbar/aurora-old-school.json")),
            (
                Preset::Photographer,
                include_str!("../../../assets/toolbar/aurora-photographer.json"),
            ),
            (Preset::Legacy, include_str!("../../../assets/toolbar/legacy.json")),
            (
                Preset::ClassicWorkspace,
                include_str!("../../../assets/toolbar/classic-workspace.json"),
            ),
        ];
        assert_eq!(files.map(|(preset, _)| preset), Preset::ALL);
        for (preset, text) in files {
            let saved = profile::read(text).expect("a valid interface");
            assert_eq!(saved.base, profile::Base::from_islands(preset.uses_islands()), "{preset:?}");
            assert!(saved.toolbar.hidden_interfaces.is_empty(), "{preset:?}");
            assert!(!saved.toolbar.locked, "{preset:?}");
            assert_eq!(preset.layout(&Layout::default()), bundled(text), "{preset:?}");
        }
        assert!(Preset::from_key("build").is_none());
    }

    /// Like the default bar (`ui::skin`), no built-in interface places the
    /// texture library (human request, 2026-11-28): skins/default/toolbars.xml
    /// has no such button, and the saved layouts the interfaces come from
    /// carried it. Customize still offers it.
    #[test]
    fn no_built_in_interface_places_the_texture_library() {
        let skin = Layout::default();
        for preset in Preset::ALL {
            let toolbar = preset.layout(&skin);
            let on_bars = Bar::ALL.into_iter().flat_map(|bar| toolbar.bar(bar, &skin).to_vec());
            let in_blocks = toolbar.drawers.values().flat_map(|drawer| drawer.buttons.clone());
            assert!(
                on_bars.chain(in_blocks).all(|button| button.command != "texture_library"),
                "{preset:?}"
            );
        }
        assert!(catalogue::find("texture_library").is_some_and(|command| command.ready));
    }

    #[test]
    fn classic_workspace_keeps_world_and_personal_preferences() {
        let skin = Layout::default();
        let mut settings = Settings {
            language: "ja".into(),
            draw_distance: 222.0,
            predict_own_motion: true,
            colored_sky_ambient: true,
            synchronize_animations: true,
            chat_show_usernames: true,
            chat_thumbnails: ChatThumbnails::Off,
            show_bug_report: false,
            send_typing_state: false,
            nearby_chat_window: crate::settings::NearbyChatWindow::Detached,
            toolbar: Some(ToolbarSettings {
                locked: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        settings.water_effects.enabled = true;
        settings.contacts.torn_off = true;
        let preset = Preset::ClassicWorkspace;
        assert!(preset.apply(&mut settings, &skin));
        assert!(settings.classic_bars && settings.classic_inventory && settings.classic_controls);
        assert!(settings.predict_own_motion && settings.colored_sky_ambient && settings.synchronize_animations);
        assert!(settings.water_effects.enabled && settings.chat_show_usernames);
        assert!(!settings.show_bug_report);
        assert!(!settings.send_typing_state);
        assert!(settings.contacts.torn_off);
        assert_eq!(settings.nearby_chat_window, crate::settings::NearbyChatWindow::Detached);
        assert_eq!(settings.chat_thumbnails, ChatThumbnails::Off);
        assert_eq!(settings.language, "ja");
        assert_eq!(settings.draw_distance, 222.0);
        let toolbar = settings.toolbar.as_ref().expect("workspace layout");
        assert!(toolbar.locked);
        assert!(toolbar.left.is_empty() && toolbar.right.is_empty());
        for command in [
            "conversations",
            "inventory",
            "worldmap",
            "view",
            "quickprefs",
            "preferences",
            drawers::INTERFACES,
        ] {
            assert!(toolbar.placed(command, &skin), "{command}");
            assert!(catalogue::find(command).is_some_and(|command| command.ready), "{command}");
        }
        let saved: Settings = serde_json::from_str(&serde_json::to_string(&settings).expect("save")).expect("restart");
        assert_eq!(saved.toolbar, settings.toolbar);
        assert_eq!(saved.toolbar_selection, settings.toolbar_selection);
        assert_eq!(Preset::from_key("classic_workspace"), Some(preset));
    }

    #[test]
    fn imports_are_advanced_native_type_actions() {
        let skin = Layout::default();
        let tiles = catalogue_view::entries(&skin, &Preset::Light.layout(&skin), &Default::default());
        let ctx = egui::Context::default();
        let mut panels = Panels::from_settings(&Settings::default());
        for (id, expected) in IMPORTS {
            let tile = tiles.iter().find(|tile| tile.button.command == id).expect("advanced import option");
            assert!(tile.in_view(true, "") && !tile.in_view(false, ""));
            assert!(catalogue::find(id).is_some_and(|command| command.ready));
            assert!(matches!(bars::run_command(&ctx, id, &mut panels), bars::BarAction::ImportType(choice) if choice == expected));
        }
    }
}
