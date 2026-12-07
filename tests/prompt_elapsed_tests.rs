//! Tests for prompt elapsed time handling
//!
//! These tests verify that the prompt command correctly handles
//! elapsed time values, including negative values from clock adjustments.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

mod common;

#[test]
fn test_negative_elapsed_time_does_not_error() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "-e", "-3", "-r", "0", "-k", "main", "-d", ""])
        .output()
        .expect("Failed to execute slick");

    assert!(
        output.status.success(),
        "Command should succeed with negative elapsed time. stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Should not contain error message
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("unexpected argument"),
        "Should not have 'unexpected argument' error"
    );
}

#[test]
fn test_negative_elapsed_time_shows_no_elapsed() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "-e", "-3", "-r", "0", "-k", "main", "-d", ""])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Negative elapsed should be treated as 0, which won't show elapsed time
    // (default threshold is 5 seconds)
    // The output should NOT contain time format patterns like "s", "m", "h", "d"
    // followed by time indicators in the elapsed time color section
    assert!(
        !stdout.contains("SLICK_PROMPT_TIME_ELAPSED_COLOR"),
        "Should not show elapsed time for negative values"
    );
}

#[test]
fn test_unrepresentable_timestamp_shows_no_elapsed() {
    let run = |args: &[&str]| {
        common::slick_command()
            .args(args)
            .output()
            .expect("run slick")
    };
    let actual = run(&["prompt", "-t", "18446744073709551615"]);
    assert!(actual.status.success());
    assert_eq!(actual.stdout, run(&["prompt", "-e", "0"]).stdout);
}

#[test]
fn test_zero_elapsed_time_shows_no_elapsed() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    // 0 seconds should not show elapsed time (threshold is 5)
    assert!(
        !stdout.contains("SLICK_PROMPT_TIME_ELAPSED_COLOR"),
        "Should not show elapsed time for 0 seconds"
    );
}

#[test]
fn test_positive_elapsed_time_above_threshold_shows_elapsed() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "-e", "10", "-r", "0", "-k", "main", "-d", ""])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    // 10 seconds should show elapsed time (above threshold of 5)
    // Should contain "10s" in the output
    assert!(
        stdout.contains("10s"),
        "Should show '10s' for 10 seconds elapsed"
    );
}

#[test]
fn test_large_negative_elapsed_time() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "-e", "-999", "-r", "0", "-k", "main", "-d", ""])
        .output()
        .expect("Failed to execute slick");

    assert!(
        output.status.success(),
        "Command should succeed with large negative elapsed time"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("999"),
        "Should not show negative elapsed time in output"
    );
}

#[test]
fn test_elapsed_time_below_threshold_not_shown() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "-e", "3", "-r", "0", "-k", "main", "-d", ""])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    // 3 seconds should not show elapsed time (below threshold of 5)
    assert!(
        !stdout.contains("3s"),
        "Should not show elapsed time for values below threshold"
    );
}
