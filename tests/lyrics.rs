use std::process::Command;

const EXPECTED_LYRICS: &str = include_str!("expected_lyrics.txt");

#[test]
fn output_matches_the_c_original() {
    let output = Command::new(env!("CARGO_BIN_EXE_xmas"))
        .output()
        .expect("the xmas binary runs");
    assert_eq!(output.status.code(), Some(9));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED_LYRICS);
}
