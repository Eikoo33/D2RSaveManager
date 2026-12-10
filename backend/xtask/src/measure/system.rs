//! Real adapters of the measurement: server process, its peak memory, clock.

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::{Arguments, Clock, Launcher, Server};

/// Launches the server command as a child process, with the variables given, without
/// `SERVER_PORT` and `SERVER_ADDRESS` (inherited or given: they would move the server off
/// `127.0.0.1:<port>`) and with `PORT` set to the measured port (whatever the variables say). Its outputs go to the standard error, so that
/// the standard output only carries the summary.
pub struct SystemLauncher;

impl Launcher for SystemLauncher {
    fn launch(&mut self, arguments: &Arguments) -> Result<Box<dyn Server>, String> {
        let program = &arguments.command[0];
        let child = Command::new(program)
            .args(&arguments.command[1..])
            .envs(arguments.variables.iter().cloned())
            .env_remove("SERVER_PORT")
            .env_remove("SERVER_ADDRESS")
            .env("PORT", arguments.port.to_string())
            .stdin(Stdio::null())
            .stdout(std::io::stderr())
            .stderr(std::io::stderr())
            .spawn()
            .map_err(|error| format!("{program}: cannot be launched ({error})"))?;
        Ok(Box::new(SystemServer { child }))
    }
}

/// The child process of the server.
struct SystemServer {
    child: Child,
}

impl Server for SystemServer {
    fn exited(&mut self) -> Option<String> {
        self.child
            .try_wait()
            .ok()
            .flatten()
            .map(|status| status.to_string())
    }

    /// Asked to Windows (`PeakWorkingSet64` of the process, through PowerShell): the true peak,
    /// without sampling.
    fn peak_memory(&mut self) -> Result<u64, String> {
        let pid = self.child.id();
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!("(Get-Process -Id {pid}).PeakWorkingSet64"),
            ])
            .output()
            .ok()
            .and_then(|output| String::from_utf8_lossy(&output.stdout).trim().parse().ok())
            .ok_or_else(|| format!("peak working set of process {pid} unreadable"))
    }

    /// Terminates the child process (and it alone), then waits for its end.
    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The clock of the system, from its creation.
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> SystemClock {
        SystemClock {
            origin: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_clock_moves_forward_while_sleeping() {
        let clock = SystemClock::new();
        let before = clock.now();
        clock.sleep(Duration::from_millis(20));
        assert!(clock.now() - before >= Duration::from_millis(20));
    }

    fn arguments(port: u16, command: &[&str]) -> Arguments {
        Arguments {
            port,
            variables: Vec::new(),
            command: command.iter().map(|v| v.to_string()).collect(),
        }
    }

    /// Waits (at most 10 s) for the end of `server` and returns its exit status.
    fn exit_status(server: &mut dyn Server) -> String {
        (0..1000)
            .find_map(|_| {
                server.exited().or_else(|| {
                    std::thread::sleep(Duration::from_millis(10));
                    None
                })
            })
            .expect("the process has not ended")
    }

    #[test]
    fn the_server_is_launched_with_port_set_to_the_measured_port() {
        let mut server = SystemLauncher
            .launch(&arguments(42, &["cmd", "/c", "exit", "%PORT%"]))
            .unwrap();
        assert_eq!(exit_status(&mut *server), "exit code: 42");
    }

    #[test]
    fn the_variables_given_are_added_to_the_environment_but_port_stays_the_measured_one() {
        let mut arguments = arguments(42, &["cmd", "/c", "exit", "%D2R_MEASURE_VALUE%%PORT%"]);
        arguments.variables = vec![
            ("D2R_MEASURE_VALUE".to_string(), "7".to_string()),
            ("PORT".to_string(), "1".to_string()),
        ];
        let mut server = SystemLauncher.launch(&arguments).unwrap();
        assert_eq!(exit_status(&mut *server), "exit code: 742");
    }

    #[test]
    fn server_port_and_server_address_are_removed_from_the_environment() {
        let mut arguments = arguments(
            42,
            &[
                "cmd",
                "/c",
                "if",
                "defined",
                "SERVER_PORT",
                "(exit",
                "1)",
                "else",
                "if",
                "defined",
                "SERVER_ADDRESS",
                "(exit",
                "2)",
                "else",
                "exit",
                "%PORT%",
            ],
        );
        arguments.variables = vec![
            ("SERVER_PORT".to_string(), "5".to_string()),
            ("SERVER_ADDRESS".to_string(), "::1".to_string()),
        ];
        let mut server = SystemLauncher.launch(&arguments).unwrap();
        assert_eq!(exit_status(&mut *server), "exit code: 42");
    }

    #[test]
    fn a_missing_program_is_an_error_naming_it() {
        let error = SystemLauncher
            .launch(&arguments(42, &["missing-program-d2r"]))
            .err()
            .unwrap();
        assert!(
            error.starts_with("missing-program-d2r: cannot be launched ("),
            "{error}"
        );
    }

    /// A server that waits 30 s without writing anything.
    fn sleeping_server() -> Box<dyn Server> {
        SystemLauncher
            .launch(&arguments(
                42,
                &["powershell", "-NoProfile", "-Command", "Start-Sleep 30"],
            ))
            .unwrap()
    }

    #[test]
    fn a_running_server_has_a_peak_memory_and_ends_once_stopped() {
        let mut server = sleeping_server();
        assert_eq!(server.exited(), None);
        let peak = server.peak_memory().unwrap();
        assert!(peak > 1024 * 1024, "{peak}");
        server.stop();
        assert_eq!(server.exited(), Some("exit code: 1".to_string()));
    }

    #[test]
    fn the_peak_memory_of_an_ended_server_is_unreadable() {
        let mut server = sleeping_server();
        server.stop();
        let error = server.peak_memory().unwrap_err();
        assert!(error.starts_with("peak working set of process "), "{error}");
        assert!(error.ends_with(" unreadable"), "{error}");
    }
}
