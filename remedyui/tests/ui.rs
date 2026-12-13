//! The app headless, through the accessibility tree, as a screen reader meets it: the same
//! numbers as the shipped app, typing, both calculators, the wiki on F1, saving and the
//! first-run import.

use std::collections::BTreeMap;

use craft_calc::legacy::LegacyItems;
use craft_calc::ui::{self, LegacySource};
use remedy_ui::a11y::Role;
use remedy_ui::input::{Key, KeyEvent};
use remedy_ui::testing::TestApp;

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("craftcalc-ui-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn start_in(dir: &std::path::Path, legacy: LegacySource) -> TestApp {
    let config = craft_calc::config().data_dir(dir.to_path_buf());
    let mut app = TestApp::new(config, move |app| ui::open(app, legacy));
    app.frames(2);
    app
}

fn none() -> LegacySource {
    LegacySource::Items(LegacyItems::default())
}

fn value(app: &TestApp, role: Role, name: &str) -> Option<String> {
    app.node(role, name).and_then(|n| n.value)
}

fn has_label(app: &TestApp, text: &str) -> bool {
    app.reader_view().iter().any(|n| n.name.as_deref() == Some(text))
}

/// Sets a number field's text as a screen reader would, then runs frames.
fn set_number(app: &mut TestApp, name: &str, nth: usize, text: &str) {
    let ui = app.ui().expect("window");
    let node = app
        .reader_view()
        .into_iter()
        .filter(|n| n.role == Role::SpinButton && n.name.as_deref() == Some(name))
        .nth(nth)
        .unwrap_or_else(|| panic!("no field {name} #{nth}"));
    assert!(ui.accessibility_set_value(node.id, text), "set {name}");
    app.frames(2);
}

#[test]
fn the_default_batch_shows_the_shipped_apps_numbers() {
    let dir = temp("default");
    let app = start_in(&dir, none());
    assert!(app.find(Role::Heading(2), "Soap Calculator").is_some());
    assert_eq!(value(&app, Role::Group, "NaOH (with SF)").as_deref(), Some("4.96"));
    for (label, v) in [
        ("Water", "11.64 oz"),
        ("Lye solution", "16.6 oz"),
        ("Fragrance", "1.06 oz"),
        ("Total oils", "35.27 oz"),
        ("Batch total", "52.93 oz"),
        ("Additives", "0 oz"),
    ] {
        assert_eq!(value(&app, Role::Group, label).as_deref(), Some(v), "{label}");
    }
    assert!(has_label(&app, "Pure lye 0% SF: 5.22 oz   Iodine: 58.4   INS: 153.9"));
    assert_eq!(value(&app, Role::Group, "Hardness").as_deref(), Some("41.6 — In ideal range"));
    assert!(has_label(&app, "Saturated : unsaturated ≈ 42:58 — a typical balanced bar sits near 40:60."));
    assert_eq!(value(&app, Role::SpinButton, "Total oils weight").as_deref(), Some("35.274"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn typing_follows_the_ceiling_and_locks_until_it_matches() {
    let dir = temp("typing");
    let mut app = start_in(&dir, none());
    // A new ceiling keeps each oil's % and recomputes its weight.
    set_number(&mut app, "Total oils weight", 0, "50");
    let weights: Vec<String> = app
        .reader_view()
        .into_iter()
        .filter(|n| n.role == Role::SpinButton && n.name.as_deref() == Some("Weight"))
        .filter_map(|n| n.value)
        .collect();
    assert_eq!(weights, ["20", "12.5", "12.5", "5"]);
    // One weight off: the results lock, as the shipped app's did.
    set_number(&mut app, "Weight", 0, "25");
    assert_eq!(value(&app, Role::Group, "NaOH (with SF)").as_deref(), Some("—"));
    assert!(
        app.reader_view().iter().any(|n| n.role == Role::Status
            && n.name.as_deref().is_some_and(|s| s.contains("10% over 100% — locked")))
    );
    // Back in balance: unlocked again.
    set_number(&mut app, "Percent of total", 0, "40");
    assert_ne!(value(&app, Role::Group, "NaOH (with SF)").as_deref(), Some("—"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_candle_calculator_and_back() {
    let dir = temp("candle");
    let mut app = start_in(&dir, none());
    assert!(app.press(Role::Tab, "✧ Candle"));
    app.frames(2);
    assert!(app.find(Role::Heading(2), "Candle Calculator").is_some());
    assert_eq!(value(&app, Role::Group, "Fragrance oil").as_deref(), Some("64 g"));
    assert_eq!(value(&app, Role::Group, "Total wax").as_deref(), Some("800 g"));
    assert_eq!(value(&app, Role::Group, "Dye blocks (est.)").as_deref(), Some("1.76 "));
    // The mode is remembered.
    drop(app);
    let app = start_in(&dir, none());
    assert!(app.find(Role::Heading(2), "Candle Calculator").is_some());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn f1_opens_the_wiki_and_escape_closes_it() {
    let dir = temp("wiki");
    let mut app = start_in(&dir, none());
    app.key(KeyEvent::press(Key::F(1)));
    app.frames(2);
    assert!(app.find(Role::Dialog, "Craft wiki").is_some(), "wiki open");
    assert!(app.find(Role::Heading(2), "Welcome to Alex's Craft Calc").is_some());
    app.key(KeyEvent::press(Key::Escape));
    app.frames(2);
    assert!(app.find(Role::Dialog, "Craft wiki").is_none(), "wiki closed");
    // An oil's info button opens its article.
    assert!(app.press(Role::Button, "Wiki: Olive Oil"));
    app.frames(2);
    assert!(app.find(Role::Heading(2), "Olive Oil").is_some());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_saved_recipe_is_there_after_a_restart() {
    let dir = temp("save");
    let mut app = start_in(&dir, none());
    assert!(app.press(Role::Button, "Save"));
    app.frames(2);
    assert!(app.find(Role::Button, "Saved (1)").is_some());
    assert!(app.find(Role::Button, "Update").is_some(), "editing the saved slot now");
    app.runner().app().persist_store().map(|s| s.flush());
    drop(app);
    let mut app = start_in(&dir, none());
    assert!(app.press(Role::Button, "Saved (1)"));
    app.frames(2);
    assert!(app.reader_view().iter().any(|n| {
        n.name.as_deref().is_some_and(|s| s.starts_with("Soap ") && s.contains("4 oils · NAOH · SF 5%"))
    }));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_first_run_brings_over_the_previous_versions_library() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/legacy-localstorage.json"
    ))
    .expect("fixture");
    let f: serde_json::Value = serde_json::from_str(&text).expect("json");
    let map: BTreeMap<String, String> = serde_json::from_value(f["localStorage"].clone()).expect("map");
    let dir = temp("import");
    let mut app = start_in(&dir, LegacySource::Items(LegacyItems::from_text("http://tauri.localhost", map)));
    // The shipped app was last in candle mode; it comes back there with its candles.
    assert!(app.find(Role::Heading(2), "Candle Calculator").is_some());
    assert!(app.find(Role::Button, "Saved (3)").is_some());
    assert!(app.press(Role::Tab, "✦ Soap"));
    app.frames(2);
    assert!(app.find(Role::Button, "Saved (3)").is_some());
    assert!(app.press(Role::Button, "Saved (3)"));
    app.frames(2);
    assert!(
        app.reader_view().iter().any(|n| n.name.as_deref().is_some_and(|s| s.starts_with("Oatmeal & honey")))
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn recalculate_balances_the_oils_and_unlocks_the_results() {
    let dir = temp("recalc");
    let mut app = start_in(&dir, none());
    set_number(&mut app, "Weight", 0, "500");
    assert_eq!(value(&app, Role::Group, "NaOH (with SF)").as_deref(), Some("—"));
    // The button in the locked results card works too (the second one in reading order).
    let ui = app.ui().expect("window");
    let buttons: Vec<_> = app
        .reader_view()
        .into_iter()
        .filter(|n| n.role == Role::Button && n.name.as_deref() == Some("Recalculate"))
        .collect();
    assert_eq!(buttons.len(), 2, "one by the oils, one on the results");
    assert!(ui.accessibility_action(buttons[1].id, remedy_ui::a11y::Action::Click));
    app.frames(2);
    assert_ne!(value(&app, Role::Group, "NaOH (with SF)").as_deref(), Some("—"));
    assert!(
        app.reader_view()
            .iter()
            .any(|n| n.role == Role::Status && n.name.as_deref().is_some_and(|s| s.contains("Unlocked")))
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Every text a screen reader reaches on the soap screen, the candle screen and a wiki
/// article, in `lang`.
fn texts_in(lang: &str) -> Vec<String> {
    let dir = temp(&format!("lang-{lang}"));
    let config = craft_calc::config().data_dir(dir.clone());
    let start = ui::Start { lang: Some(lang.into()), ..Default::default() };
    let mut app = TestApp::new(config, move |app| ui::open_at(app, none(), start.clone()));
    app.frames(3);
    let mut out = Vec::new();
    let mut grab = |app: &TestApp| {
        for n in app.reader_view() {
            out.extend(n.name);
            out.extend(n.value);
        }
    };
    grab(&app);
    app.key(KeyEvent::press(Key::F(1)));
    app.frames(2);
    grab(&app);
    app.key(KeyEvent::press(Key::Escape));
    app.frames(2);
    let tabs: Vec<_> = app.reader_view().into_iter().filter(|n| n.role == Role::Tab).collect();
    let ui = app.ui().unwrap();
    assert!(ui.accessibility_action(tabs[1].id, remedy_ui::a11y::Action::Click));
    app.frames(3);
    grab(&app);
    drop(app);
    let _ = std::fs::remove_dir_all(dir);
    out
}

#[test]
fn every_language_reaches_every_screen() {
    let en: std::collections::BTreeSet<String> = texts_in("en").into_iter().collect();
    let de: std::collections::BTreeSet<String> = texts_in("de").into_iter().collect();
    // Some words are German too ("ideal"): what reads the same in French as well is left over.
    let fr: std::collections::BTreeSet<String> = texts_in("fr").into_iter().collect();
    // Words that read the same in German, and names that are not translated.
    let same = [
        "Alex's Craft Calc",
        "Wiki",
        "F1",
        "?",
        "INS",
        "NaOH",
        "KOH",
        "g",
        "oz",
        "lb",
        "English",
        "Esc",
        "F1 Wiki",
    ];
    let left: Vec<&String> = en
        .intersection(&de)
        .filter(|s| fr.contains(*s))
        .filter(|s| s.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 3)
        .filter(|s| !same.iter().any(|x| s.as_str() == *x))
        .collect();
    assert!(
        left.is_empty(),
        "{} texts still in English:\n{}",
        left.len(),
        left.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn the_language_changes_in_place_and_keeps_the_recipe() {
    let dir = temp("switch");
    let mut app = start_in(&dir, none());
    set_number(&mut app, "Weight", 0, "500");
    // Soap ⇄ Candle keeps what was typed.
    assert!(app.press(Role::Tab, "✧ Candle"));
    app.frames(2);
    assert!(app.press(Role::Tab, "✦ Soap"));
    app.frames(2);
    assert!(
        app.reader_view()
            .iter()
            .any(|n| n.name.as_deref() == Some("Weight") && n.value.as_deref() == Some("500"))
    );
    // Language → Deutsch.
    assert!(app.press(Role::ComboBox, "Language"));
    app.frames(2);
    assert!(app.press(Role::Option, "Deutsch"));
    app.frames(3);
    assert!(
        app.find(Role::Heading(2), "Seifenrechner").is_some() || has_label(&app, "Rezeptname"),
        "German shown"
    );
    assert!(
        app.reader_view()
            .iter()
            .any(|n| n.name.as_deref() == Some("Gewicht") && n.value.as_deref() == Some("500"))
    );
    // The floating "?" opens the wiki, in German.
    assert!(app.press(Role::Button, "Handwerks-Wiki öffnen"));
    app.frames(2);
    assert!(app.find(Role::Dialog, "Handwerks-Wiki").is_some());
    app.key(KeyEvent::press(Key::Escape));
    app.frames(2);
    // About.
    assert!(app.press(Role::Button, "Über"));
    app.frames(2);
    assert!(has_label(&app, "\"Hope this helps\" - Ahmi"));
    // The choice is remembered.
    drop(app);
    let app = start_in(&dir, none());
    assert!(has_label(&app, "Rezeptname"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_1_1_profile_keeps_its_language() {
    let mut map = BTreeMap::new();
    map.insert("alien-craft-prefs".to_owned(), r#"{"lastWikiId":"welcome","locale":"ja"}"#.to_owned());
    let dir = temp("legacy-lang");
    let app = start_in(&dir, LegacySource::Items(LegacyItems::from_text("http://tauri.localhost", map)));
    assert!(has_label(&app, "レシピ名"), "Japanese shown");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn print_opens_the_print_dialog_with_the_recipe() {
    let dir = temp("print");
    let mut app = start_in(&dir, none());
    assert!(app.press(Role::Button, "Print"));
    app.frames(2);
    let prints = app.host().prints().to_vec();
    assert_eq!(prints.len(), 1, "one page to the print dialog");
    assert!(prints[0].2.contains("Olive Oil"), "the recipe is on the page");
    let _ = std::fs::remove_dir_all(dir);
}

/// Sets a text field's text as a screen reader would, then runs frames.
fn set_text(app: &mut TestApp, name: &str, text: &str) {
    let ui = app.ui().expect("window");
    let node = app
        .reader_view()
        .into_iter()
        .find(|n| n.role == Role::TextInput && n.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("no text field {name}"));
    assert!(ui.accessibility_set_value(node.id, text), "set {name}");
    app.frames(2);
}

fn saved_names(app: &TestApp) -> Vec<String> {
    app.reader_view()
        .into_iter()
        .filter(|n| n.role == Role::Button)
        .filter_map(|n| n.name)
        .filter(|s| s.contains(" — ") && s.contains(" oils · "))
        .collect()
}

#[test]
fn f1_still_opens_the_wiki_after_a_change_of_language() {
    let dir = temp("f1-lang");
    let mut app = start_in(&dir, none());
    assert!(app.press(Role::ComboBox, "Language"));
    app.frames(2);
    assert!(app.press(Role::Option, "Deutsch"));
    app.frames(3);
    app.key(KeyEvent::press(Key::F(1)));
    app.frames(2);
    assert!(app.find(Role::Dialog, "Handwerks-Wiki").is_some(), "F1 opens the wiki after a language change");
    app.key(KeyEvent::press(Key::Escape));
    app.frames(2);
    assert!(app.find(Role::Dialog, "Handwerks-Wiki").is_none());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_oil_breakdown_follows_a_new_total() {
    let dir = temp("breakdown");
    let mut app = start_in(&dir, none());
    assert!(has_label(&app, "8.82 oz · 25%"), "coconut at the default 35.274 oz");
    set_number(&mut app, "Total oils weight", 0, "50");
    assert!(has_label(&app, "20 oz · 40%"), "olive follows the new total");
    assert!(!has_label(&app, "8.82 oz · 25%"), "the old amounts are gone");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_updated_recipe_shows_and_loads_what_was_saved() {
    let dir = temp("update-list");
    let mut app = start_in(&dir, none());
    set_text(&mut app, "Recipe name", "First bar");
    assert!(app.press(Role::Button, "Save"));
    app.frames(2);
    // The saved list stays open while the recipe is renamed and updated.
    assert!(app.press(Role::Button, "Saved (1)"));
    app.frames(2);
    set_text(&mut app, "Recipe name", "Renamed bar");
    set_number(&mut app, "Superfat %", 0, "7");
    assert!(app.press(Role::Button, "Update"));
    app.frames(2);
    let names = saved_names(&app);
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].starts_with("Renamed bar — ") && names[0].contains("SF 7%"), "{names:?}");
    // Loading the row brings back what was saved last.
    set_number(&mut app, "Superfat %", 0, "5");
    assert!(app.press(Role::Button, &names[0]));
    app.frames(2);
    assert_eq!(value(&app, Role::SpinButton, "Superfat %").as_deref(), Some("7"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn overwrite_replaces_the_recipe_with_that_name_and_keeps_the_one_edited() {
    let dir = temp("overwrite");
    let mut app = start_in(&dir, none());
    set_text(&mut app, "Recipe name", "Lavender");
    assert!(app.press(Role::Button, "Save"));
    app.frames(2);
    // A second recipe, then renamed to the first one's name.
    assert!(app.press(Role::Button, "Castile-ish"));
    app.frames(2);
    assert!(app.press(Role::Button, "Save"));
    app.frames(2);
    set_text(&mut app, "Recipe name", "Lavender");
    assert!(app.press(Role::Button, "Update"));
    app.frames(2);
    assert!(app.press(Role::Button, "Overwrite"));
    app.frames(2);
    assert!(app.press(Role::Button, "Saved (2)"));
    app.frames(2);
    let names = saved_names(&app);
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("Lavender — 1 oils")), "the castile took the name: {names:?}");
    assert!(names.iter().any(|n| n.starts_with("Castile-ish — ")), "the recipe edited is kept: {names:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn deleting_a_saved_recipe_asks_first() {
    let dir = temp("delete");
    let mut app = start_in(&dir, none());
    set_text(&mut app, "Recipe name", "Keep me");
    assert!(app.press(Role::Button, "Save"));
    app.frames(2);
    assert!(app.press(Role::Button, "Saved (1)"));
    app.frames(2);
    assert!(app.press(Role::Button, "Delete Keep me"));
    app.frames(2);
    assert!(has_label(&app, "Delete “Keep me” from your saved recipes? This cannot be undone."));
    assert!(app.press(Role::Button, "Cancel"));
    app.frames(2);
    assert_eq!(saved_names(&app).len(), 1, "Cancel keeps it");
    assert!(app.press(Role::Button, "Delete Keep me"));
    app.frames(2);
    assert!(app.press(Role::Button, "Delete"));
    app.frames(2);
    assert!(saved_names(&app).is_empty(), "Delete removes it");
    assert!(has_label(&app, "No saved soap recipes yet."));
    let _ = std::fs::remove_dir_all(dir);
}
