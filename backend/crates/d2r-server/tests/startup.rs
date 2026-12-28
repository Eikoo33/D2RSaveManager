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
use d2r_test_tag::tag;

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
        ("D2R_PORT".to_owned(), port.to_owned()),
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

/// The console executable.
const SERVER: &str = env!("CARGO_BIN_EXE_d2r-server");
/// The executable without a console, launched at logon.
const AT_LOGON: &str = env!("CARGO_BIN_EXE_d2r-save-manager");

/// The executable `program`, its configuration given by `variables` only (the others are kept:
/// `LLVM_PROFILE_FILE` gathers its coverage), its output piped.
fn executable(program: &str, variables: &[(String, String)]) -> Command {
    let mut command = Command::new(program);
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy().to_uppercase();
        if name.starts_with("D2R_") {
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

#[tag(integration)]
#[test]
fn an_invalid_configuration_stops_either_executable_with_a_failure() {
    // the output of the executable without a console is read once redirected
    for program in [SERVER, AT_LOGON] {
        let dir = temporary_folder("invalid");
        let variables = variables(&dir, "abc");
        assert_eq!(port_read(&variables), None);
        let server = executable(program, &variables)
            // an unknown property is ignored
            .arg("--unknown=1")
            .spawn()
            .expect("launching the executable");
        let (ended, output) = output_within_limit(server);
        let _ = fs::remove_dir_all(&dir);
        assert!(ended, "{program} still running after {LIMIT:?}");
        assert!(!output.status.success(), "exit status: {}", output.status);
        let logs = String::from_utf8_lossy(&output.stdout);
        assert!(
            logs.contains("Invalid value of d2r.port: 'abc'"),
            "{program}: {logs}"
        );
    }
}

#[tag(integration)]
#[test]
fn the_executable_listens_and_answers_the_api() {
    let dir = temporary_folder("listening");
    let variables = variables(&dir, "0");
    assert_eq!(port_read(&variables), Some(0));
    let mut server = executable(SERVER, &variables)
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

/// The subsystem of the Windows executable at `path`, read from its PE header.
fn subsystem(path: &str) -> u16 {
    let image = fs::read(path).unwrap();
    let word = |at: usize| u16::from_le_bytes([image[at], image[at + 1]]);
    let pe = usize::from(word(0x3c)) | usize::from(word(0x3e)) << 16;
    assert_eq!(&image[pe..pe + 4], b"PE\0\0");
    // after the signature, the file header (20 bytes), then the optional header, whose
    // subsystem is at 68 bytes for PE32 and PE32+ alike
    word(pe + 4 + 20 + 68)
}

/// Subsystem of a program that runs in a console.
const WINDOWS_CUI: u16 = 3;

#[tag(integration)]
#[test]
fn the_server_runs_in_a_console() {
    // launched from a terminal, its logs show and Ctrl+C stops it
    assert_eq!(subsystem(SERVER), WINDOWS_CUI);
}

#[tag(integration)]
#[test]
fn the_backend_launched_at_logon_opens_no_console() {
    // only the icon of the notification area shows
    const WINDOWS_GUI: u16 = 2;
    assert_eq!(subsystem(AT_LOGON), WINDOWS_GUI);
}

/// Runs `program --quit` with `variables` until it ends (stopped after [`LIMIT`]): whether it
/// ended by itself, and its output.
fn quit(program: &str, variables: &[(String, String)]) -> (bool, Output) {
    let quitting = executable(program, variables)
        .arg("--quit")
        .spawn()
        .expect("launching --quit");
    output_within_limit(quitting)
}

#[tag(integration)]
#[test]
fn quit_from_either_executable_stops_the_backend_of_the_data_folder() {
    let dir = temporary_folder("quit");
    let variables = variables(&dir, "0");
    assert_eq!(port_read(&variables), Some(0));
    // no backend runs yet
    let (none_ended, none) = quit(SERVER, &variables);

    let mut server = executable(SERVER, &variables)
        .spawn()
        .expect("launching d2r-server");
    let logs = server.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut lines = BufReader::new(logs).lines().map_while(Result::ok);
        let listening = lines
            .by_ref()
            .any(|line| line.contains("Listening on http://"));
        let _ = sender.send(listening);
        // the rest of the logs, until the backend ends
        lines.collect::<Vec<_>>().join("\n")
    });
    let listening = receiver.recv_timeout(LIMIT).unwrap_or(false);
    let (quit_ended, quitting) = quit(AT_LOGON, &variables);
    let (server_ended, server) = output_within_limit(server);
    let server_logs = reader.join().unwrap();
    let _ = fs::remove_dir_all(&dir);

    assert!(none_ended && none.status.success(), "{none:?}");
    let none_logs = String::from_utf8_lossy(&none.stdout);
    assert!(
        none_logs.contains("No backend runs on this data folder"),
        "{none_logs}"
    );
    assert!(listening, "{server:?}");
    assert!(quit_ended && quitting.status.success(), "{quitting:?}");
    assert!(server_ended && server.status.success(), "{server:?}");
    assert!(
        server_logs.contains("Stopping: asked by --quit"),
        "{server_logs}"
    );
}

/// The identifiers of the types of the resources of the Windows executable at `path`, read
/// from the root of its resource section, which it must have.
fn resource_types(path: &str) -> Vec<u32> {
    let image = fs::read(path).unwrap();
    let word = |at: usize| u16::from_le_bytes([image[at], image[at + 1]]);
    let dword = |at: usize| u32::from_le_bytes(image[at..at + 4].try_into().unwrap());
    let pe = dword(0x3c) as usize;
    let optional = pe + 4 + 20;
    // the data directories follow the optional header fields, longer in PE32+
    const PE32_PLUS: u16 = 0x20b;
    let directories = optional + if word(optional) == PE32_PLUS { 112 } else { 96 };
    // the resource table is the third directory: its address, none (0) without resources
    let rva = dword(directories + 16);
    let sections = optional + usize::from(word(pe + 4 + 16));
    let root = (0..usize::from(word(pe + 4 + 2)))
        .map(|index| sections + 40 * index)
        .find_map(|section| {
            let (virtual_size, address) = (dword(section + 8), dword(section + 12));
            (address..address + virtual_size)
                .contains(&rva)
                .then(|| (rva - address + dword(section + 20)) as usize)
        })
        .expect("the section of the resources");
    // after the directory header (16 bytes), the named entries then the identified ones,
    // 8 bytes each, the identifier first
    let (named, identified) = (usize::from(word(root + 12)), usize::from(word(root + 14)));
    (named..named + identified)
        .map(|entry| dword(root + 16 + 8 * entry))
        .collect()
}

#[tag(integration)]
#[test]
fn both_executables_carry_the_icon_of_the_project() {
    // the icon shown by the Explorer, the taskbar and the list of the installed programs
    const RT_GROUP_ICON: u32 = 14;
    for program in [SERVER, AT_LOGON] {
        let types = resource_types(program);
        assert!(types.contains(&RT_GROUP_ICON), "{program}: {types:?}");
    }
}
