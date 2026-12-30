//! Measure of a scan of real saves, on demand: the folder named by `D2R_SAVES_DIR` is scanned
//! cold (empty cache), then warm (every save taken from the cache), through the file system
//! adapters. Read only: nothing is written, neither in the folder nor elsewhere.

use std::fmt::Debug;
use std::path::PathBuf;
use std::time::Instant;

use d2r_app::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
use d2r_app::scan::{Languages, MiscItems};
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_infra::fs_save_store::FsSaveStore;
use d2r_infra::system_clock::SystemClock;
use d2r_test_tag::tag;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

/// Prints the events from `INFO` up (the summary of each scan, the unreadable saves).
struct Printer;

impl Subscriber for Printer {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::INFO
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        event.record(&mut Message(*event.metadata().level()));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

/// Prints the message of an event, after its level.
struct Message(Level);

impl Visit for Message {
    fn record_debug(&mut self, _: &Field, value: &dyn Debug) {
        println!("{} {value:?}", self.0);
    }
}

#[tag(measure)]
#[test]
#[ignore = "reads the saves of the folder D2R_SAVES_DIR; run on demand with --ignored"]
fn measure_a_cold_then_a_warm_scan() {
    let saves_dir = PathBuf::from(std::env::var_os("D2R_SAVES_DIR").expect("D2R_SAVES_DIR"));
    tracing::subscriber::with_default(Printer, || {
        let start = Instant::now();
        let _describer = ItemDescriber::game(GameKind::Warlock);
        println!(
            "Tables of the game loaded in {} ms",
            start.elapsed().as_millis()
        );
        let library = SaveLibrary::new(FsSaveStore, SystemClock::local());
        let settings = ScanSettings {
            saves_dir,
            languages: Languages {
                ui: Language::En,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        };
        let start = Instant::now();
        let cold = library.current(&settings);
        println!(
            "Cold scan in {} ms: {} characters, {} shared stashes, {} items",
            start.elapsed().as_millis(),
            cold.characters.len(),
            cold.stashes.len(),
            cold.items.len()
        );
        let start = Instant::now();
        library.refresh(&settings, ScanTrigger::Manual);
        let warm = library.current(&settings);
        println!(
            "Warm scan in {} ms: {} characters, {} shared stashes, {} items",
            start.elapsed().as_millis(),
            warm.characters.len(),
            warm.stashes.len(),
            warm.items.len()
        );
    });
}
