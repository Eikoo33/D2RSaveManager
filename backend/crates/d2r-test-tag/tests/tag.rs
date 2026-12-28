//! The attribute `tag`, used as the tests of the workspace use it.

// The compiled names have two underscores in a row: the macro must allow it by itself.
#![deny(non_snake_case)]

use d2r_test_tag::tag;

/// Compiled name of the test that calls it: the harness gives it to the thread of the test.
fn compiled_name() -> String {
    std::thread::current().name().unwrap().to_string()
}

#[tag(unit)]
#[test]
fn the_type_ends_the_name_of_a_test() {
    assert_eq!(compiled_name(), "the_type_ends_the_name_of_a_test__unit");
}

#[tag(integration)]
#[tokio::test]
async fn the_type_ends_the_name_of_an_asynchronous_test() {
    assert_eq!(
        compiled_name(),
        "the_type_ends_the_name_of_an_asynchronous_test__integration"
    );
}

/// Not a test: a macro that dropped the function would make the tests vanish without any
/// failure, but `double_twice`, which is not tagged, would no longer compile.
#[tag(unit)]
fn double(number: u8) -> u8 {
    number * 2
}

fn double_twice(number: u8) -> u8 {
    double__unit(double__unit(number))
}

#[tag(unit)]
#[test]
fn the_rest_of_the_function_is_kept() {
    assert_eq!(double_twice(3), 12);
}
