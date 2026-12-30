//! Stack needed to build the game codec tables. They are built on first use, by whatever
//! thread asks first: the 1 MiB main thread of a Windows program included. A stack
//! overflow aborts the whole process instead of panicking, so the test builds the tables in
//! a child process (this same test, run again with `CHILD` set), in a thread whose stack is
//! `STACK_SIZE`, and only checks that the child succeeded.

use std::env;
use std::process::Command;
use std::thread;

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_test_tag::tag;

/// Variable telling the child process to build the tables.
const CHILD: &str = "D2R_CODEC_TABLES_STACK_CHILD";

/// Stack of the thread that builds the tables: an eighth of the Windows main thread.
const STACK_SIZE: usize = 128 * 1024;

#[tag(integration)]
#[test]
fn the_game_tables_are_built_on_a_128_kib_stack() {
    if env::var_os(CHILD).is_some() {
        let builder = thread::Builder::new().stack_size(STACK_SIZE);
        let thread = builder.spawn(|| CodecTables::game(GameKind::Warlock).stat(0).is_some());
        assert!(thread.unwrap().join().unwrap(), "stat 0 of the game");
        return;
    }
    // the output is kept: printed, it would count this test twice
    let output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "the_game_tables_are_built_on_a_128_kib_stack__integration",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "child process: {output:?}");
}
