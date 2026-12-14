use std::{fs, process::Command};

const BIN: &str = env!("CARGO_BIN_EXE_pi-clock");

#[test]
fn rejects_redirected_tui() {
    let output = Command::new(BIN)
        .args(["tui", "--no-tray"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("терминале"));
}

#[test]
fn install_replaces_file_and_can_run_again() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir
        .path()
        .join(format!("pi-clock{}", std::env::consts::EXE_SUFFIX));
    fs::write(&dest, "old").unwrap();
    for bin in [std::path::Path::new(BIN), &dest] {
        let output = Command::new(bin)
            .args(["install", "--path"])
            .arg(dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn install_does_not_overwrite_symlink_target() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("other");
    fs::write(&other, "keep").unwrap();
    let dest = dir.path().join("pi-clock");
    std::os::unix::fs::symlink(&other, &dest).unwrap();
    assert!(
        Command::new(BIN)
            .args(["install", "--path"])
            .arg(dir.path())
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(other).unwrap(), "keep");
    assert!(!dest.is_symlink());
}

#[test]
fn every_second_matches_elapsed_time() {
    for seconds in 0..86400 {
        let value = pi_clock::clock::full_time_to_pi_fraction(
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60,
        );
        assert_eq!(
            value.numerator * 21600,
            i64::from(seconds) * value.denominator
        );
    }
}
