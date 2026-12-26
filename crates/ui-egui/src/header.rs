//! The header bar (Premiere 26 layout): Home and Import / Edit / Export on the left, the document
//! title centred, the workspace name and quick actions on the right. The menus follow the mode
//! tabs; on macOS the native menu bar carries them as well.

use std::cell::RefCell;

use craft::behavior::{DisplayOrder, IconId, ItemSource, SelectionChange};
use craft::menu::MenuBarUi;
use craft::theme::variant::Tone;
use craft::theme::{CustomVariant, Emphasis, RadiusStep, Tokens, VariantLook};
use craft::ui::buttons::button::ButtonStyleKey;
use craft::ui::buttons::{Button, IconButton};
use craft::ui::contract::{BodyCx, CollectionEvent, PopupKind, Props as _, Show as _, ShowCollection as _, ShowContainer as _, Sizing, clicked};
use craft::ui::patterns::dock::{SwitcherActions, SwitcherKind, WorkspaceSwitcher};
use craft::ui::runtime::commands::CommandRef;
use craft::ui::runtime::env::with_env;
use craft::ui::shell::{Title, TitleBar, TitleCentre};
use craft::ui::style::{GlyphRole, TypeRole, Variant};
use craft::ui::tabs::{Tab, TabKind, TabStrip, TextTabLook};

use crate::FilmcraftApp;
use crate::state::Mode;

/// The modes in tab order; a tab's key is its index here. Home is the house before them.
const MODES: [Mode; 3] = [Mode::Import, Mode::Edit, Mode::Export];

/// The interface complexity levels: Débutant (index 0) and Pro (index 1).
const LEVELS: [&str; 2] = ["Débutant", "Pro"];

/// The mode tabs' source: every mode, in order, keyed by its place in [`MODES`]. With no project open the tabs show,
/// disabled: each page is an open project's.
struct ModeTabs {
    project_open: bool,
}

impl DisplayOrder<usize> for ModeTabs {
    fn len(&self) -> usize {
        MODES.len()
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn enabled(&self, _: usize) -> bool {
        self.project_open
    }
}

impl ItemSource<usize> for ModeTabs {}

/// The Débutant / Pro level tabs' source. Always enabled so the user can pick their mode anytime.
struct LevelTabs;

impl DisplayOrder<usize> for LevelTabs {
    fn len(&self) -> usize {
        LEVELS.len()
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn enabled(&self, _: usize) -> bool {
        true
    }
}

impl ItemSource<usize> for LevelTabs {}

/// The workspace commands of the switcher's list, after the workspaces themselves. The ids are the
/// automation keys' tails as well (`header.workspaces.<action>`).
const WORKSPACE_ACTIONS: [&str; 4] = ["reset", "saveChanges", "saveAs", "edit"];

/// The mode a tab names, as its automation key's tail.
fn mode_key(mode: Mode) -> &'static str {
    match mode {
        Mode::Home => "home",
        Mode::Import => "import",
        Mode::Edit => "edit",
        Mode::Export => "export",
    }
}

/// Production's Discord button: the solid accent face as a full pill, apart from the app's squarer buttons.
const DISCORD_PILL: CustomVariant = CustomVariant::new::<ButtonStyleKey>("filmcraft.discord-pill", discord_pill);

fn discord_pill(tokens: &Tokens) -> VariantLook {
    VariantLook::of(Emphasis::Solid, Tone::Accent, tokens).radius(RadiusStep::Full)
}

/// Draws the header in the title slot: Home, the mode tabs and the menus at the start, the
/// document title in the gap, then Discord, the workspace switcher with its commands (Reset to
/// Saved Layout, Save Changes to this Workspace, Save as New Workspace…, Edit Workspaces…) and the
/// quick actions at the end. A move band and the window's caption buttons are the title bar's.
///
/// With no project open (the launch screen) the bar keeps every control, Progress only while a job runs: Discord,
/// switching workspaces (their Reset, Save and Edit commands act on a project's layout), Appearance Mode and Full
/// screen work, and the mode tabs, Quick Export, Search and Volume, which act on a project, show disabled with a
/// tooltip that says to open or create one. On Home no mode tab is the shown one.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, _cx: &mut BodyCx<'_>) {
    let title = Title::new(app.document_title());
    let project_open = app.project_open();
    let home = app.ui.mode == Mode::Home;
    let show_menu_bar = app.ui.show_menu_bar;
    // The start and the end of the bar run one after the other inside one bar pass, never nested,
    // and both edit the app.
    let app = RefCell::new(app);
    // The project title shows under a native window frame too, as production's header always
    // showed it.
    // Production centred the title in the room between the menus and the end controls, not on the window.
    // Its popups (the workspace list, Quick Export) open under the bar, as production's hung from the bar's bottom edge.
    let bar = TitleBar::new().title_when_native().title_centre(TitleCentre::Gap).popups_below().show_titled(
        ui,
        title,
        |ui, _| {
            let mut guard = app.borrow_mut();
            let app: &mut FilmcraftApp = &mut guard;
            // Home at the header's icon size, as the quick actions at the end (production's 14-point house), on while
            // its page shows.
            let house = IconButton::new(
