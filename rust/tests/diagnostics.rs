use std::process::Command;

fn diagnostic(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn malformed_arguments_cannot_control_the_terminal() {
    for payload in [
        "\x1b[2J",
        "\x1b]52;c;abc\x07",
        "\x08\t\r",
        "\u{009b}2J",
        "\u{009d}52;c;abc\u{009c}",
        "\u{061c}\u{200e}\u{200f}",
        "\u{2028}\u{2029}\u{202e}",
        "\u{2066}\u{2069}",
        "\nfake status",
    ] {
        let arg = format!("bad{payload}arg");
        let flag = format!("--{arg}");
        for output in [diagnostic(&[&arg]), diagnostic(&["tui", &flag])] {
            assert!(
                output.contains("bad") && output.contains("arg"),
                "{output:?}"
            );
            assert!(!output.contains(payload), "{output:?}");
            assert!(output.chars().all(|c| c == '\n' || !c.is_control()));
        }
    }
}

#[test]
fn ordinary_errors_keep_clap_guidance_and_exit_codes() {
    let error = diagnostic(&["tui", "--unknown"]);
    assert!(error.contains("--unknown") && error.contains("\nUsage:"));
    assert!(error.contains("--help"));
    let missing = diagnostic(&["read"]);
    assert!(missing.contains("<PATH>"));
    let failed = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .args(["read", "../outside"])
        .output()
        .unwrap();
    assert_eq!(failed.status.code(), Some(1));
}
