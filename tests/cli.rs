use assert_cmd::Command;
use pretty_assertions::assert_eq;
use std::fs;

const PRG: &str = "asciir";
const EXPECTED_FILE: &str = "./tests/expected/table.txt";

// --------------------------------------------------
#[test]
fn runs() {
    let expected = fs::read_to_string(EXPECTED_FILE).unwrap();
    let output = Command::cargo_bin(PRG).unwrap().output().expect("fail");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, expected);
}

// --------------------------------------------------
#[test]
fn converts() {
    Command::cargo_bin(PRG)
        .unwrap()
        .args(["35", "%", "5", "05", " ", "32", "127", "\t"])
        .assert()
        .success()
        .stdout(
            " 35 = #\n  % = 37\n  5 = 53\n  5 = ENQ\n SP = 32\n 32 = SP\n\
            127 = DEL\n HT = 9\n",
        )
        .stderr("");
}

// --------------------------------------------------
// Bad values are reported on STDERR, the others are still converted, and
// the exit code is a failure.
#[test]
fn reports_bad_values() {
    Command::cargo_bin(PRG)
        .unwrap()
        .args(["Hey", "", "😁", "128", "35"])
        .assert()
        .failure()
        .code(1)
        .stdout(" 35 = #\n")
        .stderr(
            "Input \"Hey\" must be a single character or a codepoint\n\
            Input \"\" must be a single character or a codepoint\n\
            \"😁\" is not an ASCII character\n\
            Codepoint 128 not in the range 0-127\n",
        );
}

// --------------------------------------------------
// Output to a closed pipe (e.g., `asciir ... | head -1`) stops quietly
// with success instead of panicking.
#[test]
fn stops_quietly_on_broken_pipe() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command as StdCommand, Stdio};

    // Enough output (135 KB) to overflow the pipe's buffer, from short
    // arguments: Windows limits a command line to about 32,000 characters.
    let args = vec!["!"; 15_000];
    let mut child = StdCommand::new(assert_cmd::cargo::cargo_bin(PRG))
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut first)
        .unwrap();
    // The reader is dropped here, closing the pipe.
    let output = child.wait_with_output().unwrap();

    assert_eq!(first, "  ! = 33\n");
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
}
