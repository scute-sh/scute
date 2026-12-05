use scute_test_utils::{Interface, Scute};

#[test]
fn stdin_provides_commit_message_as_target() {
    Scute::new(env!("CARGO_BIN_EXE_scute"), Interface::CliStdin)
        .commit_message("not conventional")
        .run()
        .expect_target("not conventional");
}
