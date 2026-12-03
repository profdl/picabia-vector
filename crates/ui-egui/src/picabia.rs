//! Picabia's identity as the window shows it: the app name, the desktop app id and the About
//! window's credits. Upstream files reach these through short `// PICABIA:` seams
//! (`docs/picabia/SEAMS.md`). The settings folder is set beside the settings path, in
//! `apps/vectorcraft/src/picabia.rs` (shared with `vectorcraft-cli`, which has no UI).
//!
//! Crate, package, binary and file-format names stay VectorCraft's (`.vectorcraft` files, the
//! `vectorcraft` executable): renaming them would conflict on every upstream merge.

pub mod add_menu;
pub mod appearance;
#[cfg(test)]
mod appearance_tests;
pub mod badge;
pub mod bind_chip;
#[cfg(test)]
mod bind_chip_tests;
#[cfg(test)]
mod discover_tests;
pub mod menu;
pub mod params_panel;
pub mod physics;
#[cfg(test)]
mod physics_tests;
pub mod properties;
pub mod sim_bar;
#[cfg(test)]
mod sim_bar_tests;
pub mod sim_poke;
#[cfg(test)]
mod sim_poke_tests;
pub mod task_bar;

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::AboutLink;
use craft::ui::shell::StartLink;

/// The name the app shows: window title, app bar, macOS app menu, About window.
pub const APP_NAME: &str = "Picabia";
/// Wayland `app_id` / X11 window class (the desktop entry's name, once Picabia ships one).
pub const APP_ID: &str = "org.picabia.Picabia";
/// Picabia's source code.
pub const REPO_URL: &str = "https://github.com/profdl/picabia-vector";
/// The app Picabia is built on.
pub const UPSTREAM_NAME: &str = "VectorCraft";
/// VectorCraft's stable package and window id (`os_window::APP_ID` is Picabia's). The nightly
/// profile spec (`apps/vectorcraft/src/profile_root.rs`) fences VectorCraft's stable install with it.
pub const UPSTREAM_APP_ID: &str = "ai.storyteller.vectorcraft";
/// VectorCraft's source code.
pub const UPSTREAM_URL: &str = "https://github.com/storytold/vectorcraft";
/// Where Picabia's releases are published (Help ▸ Check for Updates opens it).
pub const RELEASES_URL: &str = "https://github.com/profdl/picabia-vector/releases";
/// Whether Picabia has a release feed of its own for VectorCraft's update checker (not yet).
pub const HAS_UPDATE_FEED: bool = false;
/// VectorCraft's Discord button (its community, not Picabia's) is left out of the app bar.
pub const SHOWS_DISCORD: bool = false;

/// `text` with VectorCraft's name replaced by Picabia's, for an upstream label that names the app
/// ("About VectorCraft"), translated first so languages that keep the Latin name read right.
pub fn rename(text: &str) -> String {
    text.replace(UPSTREAM_NAME, APP_NAME)
}

/// Menu items whose label names the app (About, Quit, the GitHub link), by command id: their
/// translated label gets Picabia's name.
pub fn names_the_app(id: &str) -> bool {
    matches!(id, "help.about" | "app.quit" | "help.github")
}

/// Help ▸ Check for Updates. VectorCraft's checker reads VectorCraft's release feed, whose download
/// would replace Picabia with VectorCraft, and Picabia has no feed of its own yet: open Picabia's
/// releases page instead. (Picabia follows VectorCraft by merging upstream.)
pub fn check_for_updates(app: &mut crate::VectorcraftApp) -> Result<serde_json::Value, String> {
    app.open_url(RELEASES_URL);
    Ok(serde_json::json!({ "url": RELEASES_URL }))
}

/// Picabia's two links (its repository and VectorCraft's) as (label, URL, icon), for the About
/// window and the Home screen.
fn link_rows() -> [(String, &'static str, &'static str); 2] {
    [
        ("github.com/profdl/picabia-vector".to_string(), REPO_URL, "git-branch"),
        (format!("{UPSTREAM_NAME}, the open-source app {APP_NAME} is built on"), UPSTREAM_URL, "external-link"),
    ]
}

/// The Home screen's links: Picabia's and VectorCraft's (in place of ArtCraft's Discord and website).
pub fn home_links() -> Vec<StartLink> {
    link_rows().into_iter().map(|(label, url, icon)| StartLink::url(label, Some(IconId::new(icon)), url)).collect()
}

/// The About tab's links: Picabia's and VectorCraft's (in place of VectorCraft's community links).
pub fn about_links() -> Vec<AboutLink> {
    link_rows().into_iter().map(|(label, url, _)| AboutLink::new(label, url)).collect()
}

/// The About tab's credit line: what Picabia is and the upstream credit (in place of the "Part of
/// ArtCraft" line). The ArtCraft name and logos are upstream's trademarks, so Picabia neither shows
/// nor links them as its own.
pub fn about_credits() -> String {
    format!(
        "{APP_NAME} is built on {UPSTREAM_NAME}: vector illustration with a live modifier stack (arrays, mirrors and \
         randomised repeats that stay editable). MIT OR Apache-2.0. Includes {UPSTREAM_NAME} by the ArtCraft team and \
         community (MIT OR Apache-2.0). Fonts: Source Sans 3, Inter, JetBrains Mono (OFL). Icons: Lucide (ISC) + \
         {UPSTREAM_NAME}. App icon: original, by the {APP_NAME} contributors."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_labels_name_picabia() {
        assert_eq!(rename("About VectorCraft"), "About Picabia");
        assert_eq!(rename("À propos de VectorCraft"), "À propos de Picabia");
        assert_eq!(rename("Swatches"), "Swatches");
    }

    #[test]
    fn check_for_updates_opens_picabias_releases_not_vectorcrafts_feed() {
        let mut app = crate::VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let r = app.run("help.checkForUpdates", serde_json::json!({}));
        assert_eq!(r, Ok(serde_json::json!({ "url": RELEASES_URL })));
        assert_eq!(app.pending_url.as_deref(), Some(RELEASES_URL));
        // A frame runs any check the command queued: none starts, so no update window opens.
        let ctx = crate::testing::ui_context();
        app.ui_ctx = Some(ctx.clone());
        crate::updates_ui::tick(&mut app, &ctx);
        crate::updates_ui::pump(&mut app, &ctx);
        assert!(crate::tests_picks::open_dialogs(&app).is_empty(), "VectorCraft's update window stays closed");
    }

    #[test]
    fn menu_items_that_name_the_app_say_picabia() {
        let app = crate::VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        for (id, label, want) in [
            ("help.about", "About VectorCraft", "About Picabia"),
            ("app.quit", "Quit VectorCraft", "Quit Picabia"),
            ("help.github", "VectorCraft on GitHub", "Picabia on GitHub"),
        ] {
            assert_eq!(crate::menus::display_label(&app, id, label), want);
        }
        // Upstream's own page keeps its name: it is a link to VectorCraft.
        assert_eq!(crate::menus::display_label(&app, "help.appPage", "VectorCraft on getartcraft.com"), "VectorCraft on getartcraft.com");
    }

    #[test]
    fn about_and_home_link_picabia_and_vectorcraft_not_artcraft() {
        let credits = about_credits();
        assert!(credits.contains(APP_NAME) && credits.contains(UPSTREAM_NAME), "{credits}");
        assert!(!credits.contains("Part of ArtCraft"), "{credits}");
        let urls: Vec<&str> = link_rows().iter().map(|(_, url, _)| *url).collect();
        assert_eq!(urls, [REPO_URL, UPSTREAM_URL]);
        assert_eq!(home_links().len(), 2);
        assert_eq!(about_links().len(), 2);
    }
}
