use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use dstat::{compare_files, compare_text, lcs_len, DiffStats};

fn temp_path(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock before epoch")
        .as_nanos();
    let mut path = std::env::temp_dir();
    path.push(format!("dstat-{}-{}-{}.txt", std::process::id(), tag, nanos));
    path
}

#[test]
fn empty_inputs_have_zero_counts() {
    assert_eq!(compare_text("", ""), DiffStats::new(0, 0, 0));
}

#[test]
fn identical_text_has_no_changes() {
    let stats = compare_text("alpha\nbeta\n", "alpha\nbeta\n");
    assert_eq!(stats, DiffStats::new(0, 0, 2));
}

#[test]
fn counts_pure_additions() {
    let stats = compare_text("alpha\n", "alpha\nbeta\ngamma\n");
    assert_eq!(stats, DiffStats::new(2, 0, 1));
}

#[test]
fn counts_pure_removals() {
    let stats = compare_text("alpha\nbeta\ngamma\n", "alpha\n");
    assert_eq!(stats, DiffStats::new(0, 2, 1));
}

#[test]
fn handles_repeated_lines_positionally() {
    let stats = compare_text("alpha\nbeta\nalpha\n", "alpha\nalpha\ngamma\n");
    assert_eq!(stats, DiffStats::new(1, 1, 2));
}

#[test]
fn ignores_line_ending_style() {
    let stats = compare_text("alpha\r\nbeta\r\n", "alpha\nbeta\n");
    assert_eq!(stats, DiffStats::new(0, 0, 2));
}

#[test]
fn trailing_newline_is_not_a_line() {
    let stats = compare_text("alpha\nbeta\n", "alpha\nbeta");
    assert_eq!(stats, DiffStats::new(0, 0, 2));
}

#[test]
fn lcs_length_is_exposed_for_tests() {
    assert_eq!(lcs_len(&["a", "b", "c"], &["a", "c"]), 2);
    assert_eq!(lcs_len(&[], &["a"]), 0);
}

#[test]
fn compare_files_reads_utf8_text() {
    let left = temp_path("left");
    let right = temp_path("right");
    fs::write(&left, "one\ntwo\n").expect("write left fixture");
    fs::write(&right, "one\nthree\n").expect("write right fixture");

    let stats = compare_files(&left, &right).expect("compare fixtures");
    assert_eq!(stats, DiffStats::new(1, 1, 1));

    let _ = fs::remove_file(&left);
    let _ = fs::remove_file(&right);
}
