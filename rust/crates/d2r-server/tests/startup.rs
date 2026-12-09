//! Startup of the `d2r-server` executable.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use d2r_server::config::Config;

/// Longest run of the executable in a test: beyond, it is stopped and the test fails.
const LIMIT: Duration = Duration::from_secs(30);

/// A folder of the test in the temporary folder of the system, emptied first.
fn temporary_folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("d2r-server-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("saves")).unwrap();
    dir
}

/// The variables of an executable on the saves and the data of `dir`, listening on `port`,
/// without the icon of the notification area.
fn variables(dir: &Path, port: &str) -> Vec<(String, String)> {
    let path = |path: PathBuf| path.display().to_string();
    vec![
        ("USERPROFILE".to_owned(), path(dir.to_path_buf())),
        ("D2R_SAVES_DIR".to_owned(), path(dir.join("saves"))),
        (
            "D2R_SETTINGS_FILE".to_owned(),
            path(dir.join("data").join("settings.json")),
        ),
        ("PORT".to_owned(), port.to_owned()),
        // no icon: a test never shows one in the notification area of the session
        ("D2R_TRAY".to_owned(), "false".to_owned()),
    ]
}

/// The port that `variables` give, none if they are invalid: checked before starting the
/// executable, so that a test never listens on a port it did not choose.
fn port_read(variables: &[(String, String)]) -> Option<u16> {
    let env = |name: &str| {
        variables
            .iter()
            .find(|(variable, _)| variable == name)
            .map(|(_, value)| value.clone())
    };
    Config::read(&[], &env, PathBuf::new())
        .ok()
        .map(|config| config.port)
}

/// The executable, its configuration given by `variables` only (the others are kept:
/// `LLVM_PROFILE_FILE` gathers its coverage), its output piped.
fn executable(variables: &[(String, String)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_d2r-server"));
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy().to_uppercase();
        if ["D2R_", "SERVER_", "SPRING_", "PORT"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        {
            command.env_remove(name);
        }
    }
    command
        .envs(variables.iter().map(|(name, value)| (name, value)))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// The output of `child` once it has ended by itself, or once stopped after [`LIMIT`]; and
/// whether it ended by itself.
fn output_within_limit(mut child: Child) -> (bool, Output) {
    let polls = LIMIT.as_millis() / 50;
    let running = (0..polls)
        .take_while(|_| {
            thread::sleep(Duration::from_millis(50));
            child.try_wait().unwrap().is_none()
        })
        .count();
    let _ = child.kill();
    (running < polls as usize, child.wait_with_output().unwrap())
}

#[test]
fn an_invalid_configuration_stops_the_executable_with_a_failure() {
    let dir = temporary_folder("invalid");
    let variables = variables(&dir, "abc");
    assert_eq!(port_read(&variables), None);
    let server = executable(&variables)
        // ignored, like Spring ignores an unknown property
        .arg("--unknown=1")
        .spawn()
        .expect("launching d2r-server");
    let (ended, output) = output_within_limit(server);
    let _ = fs::remove_dir_all(&dir);
    assert!(ended, "still running after {LIMIT:?}");
    assert!(!output.status.success(), "exit status: {}", output.status);
    let logs = String::from_utf8_lossy(&output.stdout);
    assert!(
        logs.contains("Invalid value of server.port: 'abc'"),
        "{logs}"
    );
}

#[test]
fn the_executable_listens_and_answers_the_api() {
    let dir = temporary_folder("listening");
    let variables = variables(&dir, "0");
    assert_eq!(port_read(&variables), Some(0));
    let mut server = executable(&variables)
        .spawn()
        .expect("launching d2r-server");
    let logs = server.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut lines = BufReader::new(logs).lines().map_while(Result::ok);
        let address = lines
            .by_ref()
            .find_map(|line| line.split("Listening on http://").nth(1).map(str::to_owned));
        let _ = sender.send(address);
        // the rest of the logs, until the executable ends
        lines.count()
    });
    let address = receiver.recv_timeout(LIMIT).ok().flatten();
    let status = address.as_ref().map(|address| {
        let mut stream = TcpStream::connect(address).unwrap();
        write!(
            stream,
            "GET /api/status HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    });
    // the coverage of this run is lost: the other tests cover the same code
    let _ = server.kill();
    let output = server.wait_with_output().unwrap();
    let log_file = fs::read_to_string(dir.join("data/logs/d2r-save-manager.log"));
    let _ = fs::remove_dir_all(&dir);
    let response = status.unwrap_or_else(|| {
        panic!(
            "no « Listening » line: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert!(response.starts_with("HTTP/1.1 200 OK"), "{response}");
    assert!(response.contains(r#""savesDirExists":true"#), "{response}");
    // the logs also go to the log file of the data folder
    let log_file = log_file.expect("the log file");
    assert!(log_file.contains("Listening on http://"), "{log_file}");
}
