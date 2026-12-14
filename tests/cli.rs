use assert_cmd::Command;

#[test]
fn sorts_unique_numeric_reverse_from_stdin() {
    Command::cargo_bin("cli-sort")
        .unwrap()
        .args(["-nru", "--algo", "merge"])
        .write_stdin("2\n10\n1\n10\n")
        .assert()
        .success()
        .stdout("10\n2\n1\n");
}
