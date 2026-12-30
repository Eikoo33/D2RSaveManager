//! The overlay follows the game: it starts with the game when the setting asks for it, and always
//! stops when the game closes. Only the changes count: an overlay that the player stops, or that
//! ends by itself, is not started again while the same game runs. Its end is watched at the same
//! pace.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use d2r_app::inbound::TrayFacade;

use crate::overlay_control::{OverlayControl, StartedBy, StoppedBy};

/// What makes the overlay follow the game.
pub struct GameFollower {
    app: Arc<dyn TrayFacade>,
    overlay: Arc<OverlayControl>,
    /// Whether the game ran at the last look; it did not before the first one.
    game_ran: AtomicBool,
}

impl GameFollower {
    /// Makes `overlay` follow the game and the setting read in `app`.
    pub fn new(app: Arc<dyn TrayFacade>, overlay: Arc<OverlayControl>) -> GameFollower {
        GameFollower {
            app,
            overlay,
            game_ran: AtomicBool::new(false),
        }
    }

    /// Looks at the end of the overlay, then at the game: starts or stops the overlay if the game
    /// started or closed since the last look.
    pub fn look(&self) {
        self.overlay.watch();
        let runs = self.app.game_running();
        match (self.game_ran.swap(runs, Ordering::SeqCst), runs) {
            (false, true) if self.app.overlay_starts_with_game() => {
                self.overlay.start(StartedBy::Game);
            }
            (true, false) => self.overlay.stop(StoppedBy::GameClosed),
            _ => {}
        }
    }
}

/// Makes `follower` look every `pause`, forever (until its task is aborted), on a blocking
/// thread. A look that panics is logged, and the next ones go on.
pub async fn follow(follower: Arc<GameFollower>, pause: Duration) {
    loop {
        let looking = Arc::clone(&follower);
        if let Err(error) = tokio::task::spawn_blocking(move || looking.look()).await {
            tracing::warn!("Check of the game for the overlay failed: {error}");
        }
        tokio::time::sleep(pause).await;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::Level;

    use super::{GameFollower, follow};
    use crate::overlay_control::StartedBy;
    use crate::overlay_control::fakes::{FakeProgram, control};
    use crate::overlay_link::fakes::{on_runtime, order_sent_by};
    use crate::tray::fakes::FakeApp;

    /// A follower of `app` and of the overlay of `data`, with what it acts on.
    struct Followed {
        app: Arc<FakeApp>,
        program: Arc<FakeProgram>,
        follower: GameFollower,
        data: TempDir,
    }

    fn followed(app: FakeApp) -> Followed {
        let data = TempDir::new().expect("temporary folder");
        let (app, program) = (Arc::new(app), Arc::<FakeProgram>::default());
        let overlay = Arc::new(control(&program, "127.0.0.1:8080", data.path()));
        Followed {
            follower: GameFollower::new(app.clone(), overlay),
            app,
            program,
            data,
        }
    }

    impl Followed {
        /// Looks once the game runs or not.
        fn look(&self, game_runs: bool) {
            self.app.game_running.store(game_runs, Ordering::SeqCst);
            self.follower.look();
        }
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_starts_with_the_game_once_and_stops_when_it_closes() {
        let followed = followed(FakeApp::default());
        followed.look(false);
        assert_eq!(followed.program.started(), 0);

        let ((), logs) = captured(|| followed.look(true));
        assert_eq!(followed.program.started(), 1);
        assert_eq!(
            logs,
            [(Level::INFO, "Overlay started with the game".to_owned())]
        );

        // ended during the game: not started again before the next one
        followed.program.end(0);
        followed.look(true);
        assert_eq!(followed.program.started(), 1);
        followed.look(false);
        followed.look(true);
        assert_eq!(followed.program.started(), 2);

        let (order, logs) =
            captured(|| order_sent_by(followed.data.path(), || followed.look(false)));
        assert_eq!(order, "stop");
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Stop of the overlay asked: the game closed".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn without_the_setting_the_overlay_does_not_start_with_the_game_but_still_stops_with_it() {
        let followed = followed(FakeApp {
            overlay_by_hand: true,
            ..FakeApp::default()
        });
        followed.look(true);
        assert_eq!(followed.program.started(), 0);

        // started by hand, even outside the application
        let order = order_sent_by(followed.data.path(), || followed.look(false));
        assert_eq!(order, "stop");
    }

    #[tag(unit)]
    #[test]
    fn each_look_sees_an_overlay_that_crashed() {
        let followed = followed(FakeApp::default());
        followed.look(true);
        followed.program.end(3);
        let ((), logs) = captured(|| followed.look(true));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The overlay stopped without being asked (exit code: 3)".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_started_by_hand_without_the_game_goes_on() {
        let followed = followed(FakeApp::default());
        followed.look(false);
        followed.follower.overlay.start(StartedBy::Menu);
        followed.look(false);
        assert!(followed.follower.overlay.running());
    }

    #[tag(unit)]
    #[test]
    fn the_game_is_looked_at_again_after_each_pause_even_after_a_failure() {
        let followed = followed(FakeApp {
            broken_probe: true,
            ..FakeApp::default()
        });
        let pause = Duration::from_millis(1);
        let follower = Arc::new(followed.follower);
        let looks = || followed.app.asked.lock().unwrap().len();

        let ((), logs) = captured(|| {
            on_runtime(async {
                let task = tokio::spawn(follow(follower, pause));
                let seen = async {
                    while looks() < 3 {
                        tokio::time::sleep(pause).await;
                    }
                };
                let seen = tokio::time::timeout(Duration::from_secs(5), seen).await;
                task.abort();
                assert!(seen.is_ok(), "three looks");
            });
        });

        assert!(logs.len() >= 2, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
        let start = "Check of the game for the overlay failed: ";
        assert!(logs[0].1.starts_with(start), "{logs:?}");
    }
}
