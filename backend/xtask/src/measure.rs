//! `cargo xtask measure`: start-up time, duration of a scan and peak memory of a server
//! command, launched on a given port (written for step 7 of the migration).

mod http;
mod system;

use std::io::Write;
use std::time::Duration;

/// Pause between two probes of `GET /api/status` during the start-up.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Longest wait for the first 200 of `GET /api/status`.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

/// Arguments of `cargo xtask measure`.
#[derive(clap::Args)]
pub struct Arguments {
    /// Port the server listens on (D2R_PORT is set to it), 8080 refused
    #[arg(long, value_parser = parse_port)]
    pub port: u16,
    /// Variable added to the environment of the server
    #[arg(long = "env", value_name = "NAME=VALUE", value_parser = parse_variable)]
    pub variables: Vec<(String, String)>,
    /// Server command and its arguments
    #[arg(last = true, required = true, value_name = "COMMAND")]
    pub command: Vec<String>,
}

/// The port of the installed application, which the measures leave alone.
const INSTALLED_PORT: u16 = 8080;

fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(INSTALLED_PORT) => Err(format!(
            "{INSTALLED_PORT} is the port of the installed application"
        )),
        Ok(port) if port > 0 => Ok(port),
        _ => Err("expected a port from 1 to 65535".to_string()),
    }
}

fn parse_variable(text: &str) -> Result<(String, String), String> {
    match text.split_once('=') {
        Some((name, value)) if !name.is_empty() => Ok((name.to_string(), value.to_string())),
        _ => Err("expected NAME=VALUE".to_string()),
    }
}

/// A response of the server: its HTTP status and its body.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

/// HTTP requests to the server on `127.0.0.1`.
pub trait Http {
    /// Sends `method path` to `port` and returns the response.
    fn request(&self, method: &str, port: u16, path: &str) -> Result<Response, String>;
}

/// Time: an instant measured from an arbitrary origin, and a pause.
pub trait Clock {
    fn now(&self) -> Duration;
    fn sleep(&self, duration: Duration);
}

/// A server process launched by the tool.
pub trait Server {
    /// The exit status of the process if it has ended.
    fn exited(&mut self) -> Option<String>;
    /// Peak working set of the process, in bytes.
    fn peak_memory(&mut self) -> Result<u64, String>;
    /// Stops the process (and it alone) and waits for its end.
    fn stop(&mut self);
}

/// Launches the server command.
pub trait Launcher {
    fn launch(&mut self, arguments: &Arguments) -> Result<Box<dyn Server>, String>;
}

/// What is measured.
#[derive(Debug, PartialEq)]
pub struct Measurements {
    /// From the launch to the first 200 of `GET /api/status`.
    pub startup: Duration,
    /// The scan at start-up, without cache: `durationMs` of its run in the history.
    pub startup_scan: Duration,
    /// Round trip of `POST /api/rescan`, which answers once the scan, with its cache, is done.
    pub rescan: Duration,
    /// Peak working set, in bytes.
    pub peak_memory: u64,
}

/// Measures the server command of `arguments` and prints the result; returns the exit code.
pub fn run(arguments: &Arguments, output: &mut dyn Write) -> u8 {
    report(
        measure(
            arguments,
            &mut system::SystemLauncher,
            &http::TcpHttp,
            &system::SystemClock::new(),
        ),
        output,
    )
}

/// Prints the measurements (or the failure) and returns the exit code: 0, or 1 if the
/// measurement failed.
pub fn report(measured: Result<Measurements, String>, output: &mut dyn Write) -> u8 {
    match measured {
        Ok(measured) => {
            let _ = write!(
                output,
                "startup: {} ms\nstartup scan (cold): {} ms\nrescan (warm): {} ms\n\
                 peak working set: {:.1} MiB\n",
                measured.startup.as_millis(),
                measured.startup_scan.as_millis(),
                measured.rescan.as_millis(),
                measured.peak_memory as f64 / (1024.0 * 1024.0)
            );
            0
        }
        Err(error) => {
            let _ = writeln!(output, "measure failed: {error}");
            1
        }
    }
}

/// Launches the server, measures it, then stops it.
pub fn measure(
    arguments: &Arguments,
    launcher: &mut dyn Launcher,
    http: &dyn Http,
    clock: &dyn Clock,
) -> Result<Measurements, String> {
    let port = arguments.port;
    if http.request("GET", port, "/api/status").is_ok() {
        return Err(format!(
            "port {port} already answers: another server is running on it"
        ));
    }
    let start = clock.now();
    let mut server = launcher.launch(arguments)?;
    let measured = observe(&mut *server, port, http, clock, start);
    server.stop();
    measured
}

/// Measures the server launched at `start`.
fn observe(
    server: &mut dyn Server,
    port: u16,
    http: &dyn Http,
    clock: &dyn Clock,
    start: Duration,
) -> Result<Measurements, String> {
    loop {
        if let Some(status) = server.exited() {
            return Err(format!("the server exited before answering ({status})"));
        }
        if http
            .request("GET", port, "/api/status")
            .is_ok_and(|response| response.status == 200)
        {
            break;
        }
        if clock.now() - start >= STARTUP_TIMEOUT {
            return Err(format!(
                "no 200 answer of GET /api/status within {} s",
                STARTUP_TIMEOUT.as_secs()
            ));
        }
        clock.sleep(POLL_INTERVAL);
    }
    let startup = clock.now() - start;
    let startup_scan = loop {
        if let Some(duration) = startup_scan(http.request("GET", port, SCANS))? {
            break duration;
        }
        if clock.now() - start >= STARTUP_TIMEOUT {
            return Err(format!(
                "no STARTUP scan at the top of the history within {} s",
                STARTUP_TIMEOUT.as_secs()
            ));
        }
        clock.sleep(POLL_INTERVAL);
    };
    let before = clock.now();
    match http
        .request("POST", port, "/api/rescan")
        .map(|response| response.status)
    {
        Ok(200) => {}
        Ok(status) => return Err(format!("POST /api/rescan answered {status}")),
        Err(error) => return Err(format!("POST /api/rescan failed: {error}")),
    }
    let rescan = clock.now() - before;
    Ok(Measurements {
        startup,
        startup_scan,
        rescan,
        peak_memory: server.peak_memory()?,
    })
}

/// The last run of the scan history.
const SCANS: &str = "/api/scans?page=0&size=1";

/// The duration of the start-up scan if it is the last run of the history `page`, `None` if
/// another run (or none) is the last one.
fn startup_scan(page: Result<Response, String>) -> Result<Option<Duration>, String> {
    let page = page.map_err(|error| format!("GET {SCANS} failed: {error}"))?;
    if page.status != 200 {
        return Err(format!("GET {SCANS} answered {}", page.status));
    }
    let page: serde_json::Value = serde_json::from_str(&page.body)
        .map_err(|error| format!("GET {SCANS}: unreadable page ({error})"))?;
    let last = &page["items"][0];
    if last["triggerType"] != "STARTUP" {
        return Ok(None);
    }
    last["durationMs"]
        .as_u64()
        .map(|millis| Some(Duration::from_millis(millis)))
        .ok_or_else(|| format!("GET {SCANS}: STARTUP run without durationMs"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::rc::Rc;

    use d2r_test_tag::tag;

    const MIB: u64 = 1024 * 1024;

    /// Fake clock: `sleep` moves the time forward.
    #[derive(Default)]
    struct FakeClock {
        now: Cell<Duration>,
    }

    impl FakeClock {
        fn advance(&self, duration: Duration) {
            self.now.set(self.now.get() + duration);
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Duration {
            self.now.get()
        }

        fn sleep(&self, duration: Duration) {
            self.advance(duration);
        }
    }

    /// An expected request (`"GET /api/status"`), its answer and its duration in milliseconds.
    type Exchange = (&'static str, Result<Response, String>, u64);

    /// Fake HTTP: answers the expected requests in order, each taking its time on the clock.
    struct FakeHttp {
        clock: Rc<FakeClock>,
        exchanges: RefCell<VecDeque<Exchange>>,
        otherwise: Option<(&'static str, u64)>,
    }

    impl FakeHttp {
        fn new(clock: &Rc<FakeClock>) -> FakeHttp {
            FakeHttp {
                clock: Rc::clone(clock),
                exchanges: RefCell::default(),
                otherwise: None,
            }
        }

        /// Once the expected requests are answered, `GET /api/status` fails with `error`
        /// after `millis`.
        fn otherwise(mut self, error: &'static str, millis: u64) -> Self {
            self.otherwise = Some((error, millis));
            self
        }

        /// Expects `request` (`"GET /api/status"`), which answers `answer` (a status without
        /// body, or an error) after `millis`.
        fn expect(self, request: &'static str, answer: Result<u16, &str>, millis: u64) -> Self {
            let answer = answer.map(|status| (status, ""));
            self.expect_body(request, answer, millis)
        }

        /// Expects `request`, which answers `answer` (a status and a body, or an error) after
        /// `millis`.
        fn expect_body(
            self,
            request: &'static str,
            answer: Result<(u16, &str), &str>,
            millis: u64,
        ) -> Self {
            self.exchanges.borrow_mut().push_back((
                request,
                answer
                    .map(|(status, body)| Response {
                        status,
                        body: body.to_string(),
                    })
                    .map_err(str::to_string),
                millis,
            ));
            self
        }

        fn remaining(&self) -> usize {
            self.exchanges.borrow().len()
        }
    }

    impl Http for FakeHttp {
        fn request(&self, method: &str, port: u16, path: &str) -> Result<Response, String> {
            assert_eq!(port, PORT);
            let next = self.exchanges.borrow_mut().pop_front();
            let (expected, answer, millis) = next
                .or_else(|| {
                    self.otherwise
                        .map(|(error, millis)| ("GET /api/status", Err(error.to_string()), millis))
                })
                .expect("a request beyond the expected ones");
            assert_eq!(format!("{method} {path}"), expected);
            self.clock.advance(Duration::from_millis(millis));
            answer
        }
    }

    /// What the fake launcher and its server record: the time of the launch and the stops.
    #[derive(Default)]
    struct Record {
        stops: Cell<u32>,
        launched_at: Cell<Option<Duration>>,
    }

    struct FakeServer {
        record: Rc<Record>,
        peak: Result<u64, String>,
        exit: Option<String>,
    }

    impl Server for FakeServer {
        fn exited(&mut self) -> Option<String> {
            self.exit.clone()
        }

        fn peak_memory(&mut self) -> Result<u64, String> {
            self.peak.clone()
        }

        fn stop(&mut self) {
            self.record.stops.set(self.record.stops.get() + 1);
        }
    }

    /// Fake launcher: gives its server (or its error) and records the time of the launch.
    struct FakeLauncher {
        clock: Rc<FakeClock>,
        record: Rc<Record>,
        peak: Result<u64, String>,
        exit: Option<String>,
        failure: Option<String>,
    }

    impl FakeLauncher {
        fn new(clock: &Rc<FakeClock>, peak: Result<u64, &str>) -> FakeLauncher {
            FakeLauncher {
                clock: Rc::clone(clock),
                record: Rc::default(),
                peak: peak.map_err(str::to_string),
                exit: None,
                failure: None,
            }
        }

        fn failing(mut self, error: &str) -> Self {
            self.failure = Some(error.to_string());
            self
        }

        fn exiting(mut self, status: &str) -> Self {
            self.exit = Some(status.to_string());
            self
        }
    }

    impl Launcher for FakeLauncher {
        fn launch(&mut self, arguments: &Arguments) -> Result<Box<dyn Server>, String> {
            assert_eq!(arguments.command, ["server", "--flag"]);
            self.record.launched_at.set(Some(self.clock.now()));
            match self.failure.clone() {
                Some(error) => Err(error),
                None => Ok(Box::new(FakeServer {
                    record: Rc::clone(&self.record),
                    peak: self.peak.clone(),
                    exit: self.exit.clone(),
                })),
            }
        }
    }

    const PORT: u16 = 18191;

    /// The request of the last run of the scan history.
    const GET_SCANS: &str = "GET /api/scans?page=0&size=1";

    /// A page of the scan history whose last run has `trigger` and lasted `millis`.
    fn scans(trigger: &str, millis: u64) -> String {
        serde_json::json!({
            "items": [{ "triggerType": trigger, "durationMs": millis, "itemCount": 439 }],
            "total": 3
        })
        .to_string()
    }

    fn arguments() -> Arguments {
        Arguments {
            port: PORT,
            variables: Vec::new(),
            command: vec!["server".to_string(), "--flag".to_string()],
        }
    }

    #[tag(unit)]
    #[test]
    fn the_startup_the_scan_and_the_peak_memory_are_measured_then_the_server_stopped() {
        let clock = Rc::new(FakeClock::default());
        clock.advance(Duration::from_secs(5));
        let http = FakeHttp::new(&clock)
            .expect("GET /api/status", Err("refused"), 2)
            .expect("GET /api/status", Err("refused"), 100)
            .expect("GET /api/status", Ok(503), 30)
            .expect("GET /api/status", Ok(200), 20)
            .expect_body(GET_SCANS, Ok((200, r#"{"items":[],"total":0}"#)), 5)
            .expect_body(GET_SCANS, Ok((200, &scans("SCHEDULED", 99))), 5)
            .expect_body(GET_SCANS, Ok((200, &scans("STARTUP", 1234))), 5)
            .expect("POST /api/rescan", Ok(200), 1500);
        let mut launcher = FakeLauncher::new(&clock, Ok(300 * MIB));

        let measured = measure(&arguments(), &mut launcher, &http, &*clock).unwrap();

        assert_eq!(
            launcher.record.launched_at.get(),
            Some(Duration::from_millis(5002)),
            "launched once the port is known to be free"
        );
        assert_eq!(
            measured,
            Measurements {
                startup: Duration::from_millis(100 + 30 + 20) + 2 * POLL_INTERVAL,
                startup_scan: Duration::from_millis(1234),
                rescan: Duration::from_millis(1500),
                peak_memory: 300 * MIB,
            }
        );
        assert_eq!(launcher.record.stops.get(), 1);
        assert_eq!(http.remaining(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_port_already_answering_is_refused_without_launching_anything() {
        let clock = Rc::new(FakeClock::default());
        let http = FakeHttp::new(&clock).expect("GET /api/status", Ok(404), 1);
        let mut launcher = FakeLauncher::new(&clock, Ok(MIB));

        assert_eq!(
            measure(&arguments(), &mut launcher, &http, &*clock),
            Err("port 18191 already answers: another server is running on it".to_string())
        );
        assert_eq!(launcher.record.launched_at.get(), None);
    }

    #[tag(unit)]
    #[test]
    fn a_launch_failure_is_reported() {
        let clock = Rc::new(FakeClock::default());
        let http = FakeHttp::new(&clock).expect("GET /api/status", Err("refused"), 1);
        let mut launcher = FakeLauncher::new(&clock, Ok(MIB)).failing("server: cannot be launched");

        assert_eq!(
            measure(&arguments(), &mut launcher, &http, &*clock),
            Err("server: cannot be launched".to_string())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_server_exiting_before_answering_is_reported_and_stopped() {
        let clock = Rc::new(FakeClock::default());
        let http = FakeHttp::new(&clock).expect("GET /api/status", Err("refused"), 1);
        let mut launcher = FakeLauncher::new(&clock, Ok(MIB)).exiting("exit code: 1");

        assert_eq!(
            measure(&arguments(), &mut launcher, &http, &*clock),
            Err("the server exited before answering (exit code: 1)".to_string())
        );
        assert_eq!(launcher.record.stops.get(), 1);
        assert_eq!(http.remaining(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_server_not_answering_within_the_startup_timeout_is_reported_and_stopped() {
        let clock = Rc::new(FakeClock::default());
        // Each probe takes 10.9 s, then the pause: the 11th ends exactly at the timeout.
        let http = FakeHttp::new(&clock).otherwise("refused", 10_900);
        let mut launcher = FakeLauncher::new(&clock, Ok(MIB));

        assert_eq!(
            measure(&arguments(), &mut launcher, &http, &*clock),
            Err("no 200 answer of GET /api/status within 120 s".to_string())
        );
        assert_eq!(launcher.record.stops.get(), 1);
        assert_eq!(
            clock.now(),
            Duration::from_millis(10_900) + STARTUP_TIMEOUT,
            "port probe, then 11 probes and 10 pauses"
        );
    }

    /// Measures a server that starts at once and whose rescan answers `rescan`.
    fn measure_rescan(
        rescan: Result<u16, &str>,
        peak: Result<u64, &str>,
    ) -> (Result<Measurements, String>, u32) {
        let clock = Rc::new(FakeClock::default());
        let http = FakeHttp::new(&clock)
            .expect("GET /api/status", Err("refused"), 1)
            .expect("GET /api/status", Ok(200), 1)
            .expect_body(GET_SCANS, Ok((200, &scans("STARTUP", 1))), 1)
            .expect("POST /api/rescan", rescan, 1);
        let mut launcher = FakeLauncher::new(&clock, peak);
        let measured = measure(&arguments(), &mut launcher, &http, &*clock);
        (measured, launcher.record.stops.get())
    }

    #[tag(unit)]
    #[test]
    fn a_failed_rescan_is_reported_and_the_server_stopped() {
        assert_eq!(
            measure_rescan(Err("connection reset"), Ok(MIB)),
            (
                Err("POST /api/rescan failed: connection reset".to_string()),
                1
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_rescan_answering_another_status_than_200_is_reported_and_the_server_stopped() {
        assert_eq!(
            measure_rescan(Ok(500), Ok(MIB)),
            (Err("POST /api/rescan answered 500".to_string()), 1)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_peak_memory_is_reported_and_the_server_stopped() {
        assert_eq!(
            measure_rescan(Ok(200), Err("peak working set unreadable")),
            (Err("peak working set unreadable".to_string()), 1)
        );
    }

    fn printed(measured: Result<Measurements, String>) -> (u8, String) {
        let mut text = Vec::new();
        let code = report(measured, &mut text);
        (code, String::from_utf8(text).unwrap())
    }

    #[tag(unit)]
    #[test]
    fn the_measurements_are_printed_in_milliseconds_and_mebibytes() {
        assert_eq!(
            printed(Ok(Measurements {
                startup: Duration::from_micros(812_600),
                startup_scan: Duration::from_millis(4321),
                rescan: Duration::from_millis(1532),
                peak_memory: 245 * MIB + MIB / 4,
            })),
            (
                0,
                "startup: 812 ms\nstartup scan (cold): 4321 ms\nrescan (warm): 1532 ms\n\
                 peak working set: 245.2 MiB\n"
                    .to_string()
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_is_printed_and_exits_with_code_1() {
        assert_eq!(
            printed(Err("POST /api/rescan answered 500".to_string())),
            (
                1,
                "measure failed: POST /api/rescan answered 500\n".to_string()
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_port_is_a_number_from_1_to_65535_but_8080() {
        assert_eq!(parse_port("18191"), Ok(18191));
        assert_eq!(parse_port("1"), Ok(1));
        assert_eq!(parse_port("65535"), Ok(65535));
        for text in ["0", "65536", "-1", "abc", ""] {
            assert_eq!(
                parse_port(text),
                Err("expected a port from 1 to 65535".to_string()),
                "{text}"
            );
        }
        assert_eq!(
            parse_port("8080"),
            Err("8080 is the port of the installed application".to_string())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_variable_is_a_name_then_its_value_after_the_first_equals_sign() {
        assert_eq!(
            parse_variable("D2R_SAVES_DIR=C:\\copy"),
            Ok(("D2R_SAVES_DIR".to_string(), "C:\\copy".to_string()))
        );
        assert_eq!(
            parse_variable("D2R_OPTIONS=-Da=b"),
            Ok(("D2R_OPTIONS".to_string(), "-Da=b".to_string()))
        );
        assert_eq!(
            parse_variable("EMPTY="),
            Ok(("EMPTY".to_string(), String::new()))
        );
        for text in ["NAME", "=value", ""] {
            assert_eq!(
                parse_variable(text),
                Err("expected NAME=VALUE".to_string()),
                "{text}"
            );
        }
    }

    /// Measures a server that starts at once and whose history answers `page`.
    fn measure_history(page: Result<(u16, &str), &str>) -> (Result<Measurements, String>, u32) {
        let clock = Rc::new(FakeClock::default());
        let http = FakeHttp::new(&clock)
            .expect("GET /api/status", Err("refused"), 1)
            .expect("GET /api/status", Ok(200), 1)
            .expect_body(GET_SCANS, page, 1);
        let mut launcher = FakeLauncher::new(&clock, Ok(MIB));
        let measured = measure(&arguments(), &mut launcher, &http, &*clock);
        assert_eq!(http.remaining(), 0);
        (measured, launcher.record.stops.get())
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_scan_history_is_reported_and_the_server_stopped() {
        for (page, error) in [
            (
                Err("connection reset"),
                "GET /api/scans?page=0&size=1 failed: connection reset",
            ),
            (Ok((500, "{}")), "GET /api/scans?page=0&size=1 answered 500"),
            (
                Ok((200, r#"{"items":[{"triggerType":"STARTUP"}]}"#)),
                "GET /api/scans?page=0&size=1: STARTUP run without durationMs",
            ),
        ] {
            assert_eq!(
                measure_history(page),
                (Err(error.to_string()), 1),
                "{page:?}"
            );
        }
        let (measured, stops) = measure_history(Ok((200, "<html>")));
        let error = measured.unwrap_err();
        assert!(
            error.starts_with("GET /api/scans?page=0&size=1: unreadable page ("),
            "{error}"
        );
        assert_eq!(stops, 1);
    }

    #[tag(unit)]
    #[test]
    fn a_startup_scan_missing_from_the_history_within_the_timeout_is_reported() {
        let clock = Rc::new(FakeClock::default());
        let http = FakeHttp::new(&clock)
            .expect("GET /api/status", Err("refused"), 30_000)
            .expect("GET /api/status", Ok(200), 1)
            .expect_body(GET_SCANS, Ok((200, &scans("MANUAL", 5))), 59_999)
            .expect_body(GET_SCANS, Ok((200, &scans("MANUAL", 5))), 59_990);
        let mut launcher = FakeLauncher::new(&clock, Ok(MIB));

        assert_eq!(
            measure(&arguments(), &mut launcher, &http, &*clock),
            Err("no STARTUP scan at the top of the history within 120 s".to_string())
        );
        assert_eq!(launcher.record.stops.get(), 1);
        assert_eq!(clock.now(), Duration::from_secs(30) + STARTUP_TIMEOUT);
    }
}
