use assert_cmd::Command;

mod common;

#[test]
fn import_module_does_not_download_expected_files_when_dry_run_true() {
    let project = common::FakeUnityProject::new();

    Command::cargo_bin("uinit")
        .unwrap()
        .current_dir(project.path())
        .args(&["init", "--template", "game", "MyGameProject"])
        .assert()
        .success();

    // download cmd from alias
    Command::cargo_bin("uinit")
        .unwrap()
        .current_dir(project.path())
        .args(&["add", "--module", "tools", "--dry-run"])
        .assert()
        .success();

    // validate that a new folder was created in Assets/Scripts/Tools
    for folder in &["Assets/MyGameProject/Scripts/Tools"] {
        assert!(!project.path().join(folder).is_dir());
    }
}

#[test]
fn import_module_does_not_download_expected_files_when_dry_run_false() {
    let project = common::FakeUnityProject::new();

    Command::cargo_bin("uinit")
        .unwrap()
        .current_dir(project.path())
        .args(&["init", "--template", "game", "MyGameProject"])
        .assert()
        .success();

    // download cmd from alias
    Command::cargo_bin("uinit")
        .unwrap()
        .current_dir(project.path())
        .args(&["add", "--module", "core"])
        .assert()
        .success();

    // validate that a new folder was created in Assets/Scripts/Tools
    for folder in &["Assets/MyGameProject/Scripts/Core"] {
        assert!(project.path().join(folder).is_dir());
    }
}
