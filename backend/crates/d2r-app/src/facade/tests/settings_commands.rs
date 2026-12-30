//! The commands of the settings through the facade: each change applied, the scans it causes and its refusals.

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_test_tag::tag;

use crate::history::history_store::HistoryPageSize;
use crate::inbound::{Application, SettingsCommands};
use crate::scan::library::ScanTrigger;
use crate::scan::scan_history::ScanFilter;
use crate::settings::log_level::LogLevel;
use crate::settings::overlay_place::OverlayPlace;
use crate::settings::overlay_shortcut::OverlayShortcut;
use crate::settings::settings_store::StoredSettings;
use crate::settings::{SettingsError, SettingsUpdate};

use super::{Fixture, MINUTE, SECOND, T0, at, scan_settings, with_lydia};

#[tag(unit)]
#[test]
fn the_level_of_the_logs_is_applied_once_the_settings_are_read_then_after_each_change() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    assert_eq!(fixture.log_levels.applied(), [LogLevel::Info]);

    let update = SettingsUpdate {
        log_level: Some(LogLevel::Debug),
        ..SettingsUpdate::default()
    };
    assert_eq!(
        facade
            .update_settings(&update)
            .map(|s| s.settings.log_level),
        Ok(LogLevel::Debug)
    );

    assert_eq!(
        fixture.log_levels.applied(),
        [LogLevel::Info, LogLevel::Debug]
    );
}

#[tag(unit)]
#[test]
fn a_new_scan_interval_reschedules_the_periodic_scan() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    facade.start_scans();
    fixture.clock.set(T0 + SECOND);

    let settings = facade
        .update_settings(&SettingsUpdate {
            scan_interval_minutes: Some(20),
            ..SettingsUpdate::default()
        })
        .unwrap();

    assert_eq!(settings.settings.scan_interval_minutes, 20);
    assert_eq!(facade.next_scan_at(), at(T0 + SECOND + 20 * MINUTE));
}

#[tag(integration)]
#[test]
fn showing_the_misc_items_scans_again_with_them_listed_and_a_new_revision() {
    let facade = with_lydia("en").facade();
    let hidden = facade.snapshot(&scan_settings(&facade));
    facade
        .update_settings(&SettingsUpdate {
            show_misc_items: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();

    let listed = facade.snapshot(&scan_settings(&facade));

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_ne!(listed.fingerprint, hidden.fingerprint);
    // her key, her two tomes, her quiver and the twelve potions of her belt
    assert_eq!(listed.items.len(), hidden.items.len() + 16);
    assert_eq!(hidden.hidden_items["/Lydia"].len(), 4);
    assert_eq!(listed.hidden_items["/Lydia"], []);
}

#[tag(integration)]
#[test]
fn the_settings_of_the_overlay_do_not_scan_again() {
    let facade = with_lydia("en").facade();
    let before = facade.snapshot(&scan_settings(&facade));
    let trigger = facade.last_scan_trigger();
    let scans = || {
        let size = HistoryPageSize::new(10).expect("a page size");
        facade.scan_page(ScanFilter::All, 0, size).total
    };
    let scans_before = scans();
    let version = facade.versioned_settings().version;

    let changed = facade
        .update_settings(&SettingsUpdate {
            overlay_opacity: Some(80),
            overlay_start_with_game: Some(false),
            overlay_place: Some(OverlayPlace::Right),
            overlay_shortcut: OverlayShortcut::parse("Alt+F5"),
            ..SettingsUpdate::default()
        })
        .unwrap();

    assert_eq!(changed.version, version + 1);
    assert_eq!(changed.settings.overlay_opacity, 80);
    assert!(!changed.settings.overlay_start_with_game);
    assert_eq!(changed.settings.overlay_place, OverlayPlace::Right);
    assert_eq!(changed.settings.overlay_shortcut.to_string(), "Alt+F5");
    let after = facade.snapshot(&scan_settings(&facade));
    assert_eq!(after.fingerprint, before.fingerprint);
    assert_eq!(facade.last_scan_trigger(), trigger);
    assert_eq!(scans(), scans_before);
}

#[tag(integration)]
#[test]
fn choosing_another_mode_scans_again_and_shows_it_even_without_saves() {
    let facade = with_lydia("en").facade();
    let warlock = facade.snapshot(&scan_settings(&facade));
    let expansion = GameMode::new(GameKind::Expansion, true);
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(GameKind::Expansion),
            hardcore: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();

    let next = facade.snapshot(&scan_settings(&facade));

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_ne!(next.fingerprint, warlock.fingerprint);
    // Lydia is the only save, of another mode: the mode chosen is shown, empty
    assert_eq!(next.game_mode, expansion);
    assert_eq!(next.game_modes, [GameMode::default()]);
    assert!(next.characters.is_empty());
}

#[tag(unit)]
#[test]
fn a_number_of_floating_cards_edited_in_the_file_is_served_after_the_next_change() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    let before = facade.versioned_settings();
    fixture.settings.replace(StoredSettings {
        max_floating_cards: Some(3),
        ..StoredSettings::default()
    });

    facade.update_settings(&SettingsUpdate::default()).unwrap();

    let after = facade.versioned_settings();
    assert_eq!(after.settings.max_floating_cards, 3);
    assert_eq!(after.version, before.version + 1);
}

#[tag(unit)]
#[test]
fn a_refused_setting_changes_nothing() {
    let facade = Fixture::new().facade();
    let refused = facade.update_settings(&SettingsUpdate {
        scan_interval_minutes: Some(-1),
        ..SettingsUpdate::default()
    });
    assert!(matches!(
        refused,
        Err(SettingsError::ScanIntervalOutOfRange { .. })
    ));
    assert_eq!(facade.settings().scan_interval_minutes, 10);
}

#[tag(unit)]
#[test]
fn a_rescan_scans_with_the_manual_trigger() {
    let facade = Fixture::new().facade();
    facade.snapshot(&scan_settings(&facade));

    facade.rescan(&scan_settings(&facade));

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Manual));
    assert_eq!(
        facade
            .scan_page(
                ScanFilter::All,
                0,
                HistoryPageSize::new(10).expect("a page size")
            )
            .total,
        2
    );
}
