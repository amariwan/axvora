use std::{fs, process::Command};

#[test]
fn service_extraction_plan_and_confirmed_extraction() -> Result<(), Box<dyn std::error::Error>> {
    let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .ok_or("workspace root exists")?;
    let output_parent = tempfile::tempdir()?;
    let extracted_output = output_parent.path().join("extracted_catalog");

    // 1. Dry run / plan preview does not create output files
    let plan_output = Command::new(env!("CARGO_BIN_EXE_axvora"))
        .current_dir(workspace_root)
        .arg("service")
        .arg("extract")
        .arg("--dry-run")
        .arg("--output")
        .arg(&extracted_output)
        .arg("catalog")
        .output()?;
    assert!(
        plan_output.status.success(),
        "dry-run extract should succeed: {}",
        String::from_utf8_lossy(&plan_output.stderr)
    );
    let plan_stdout = String::from_utf8_lossy(&plan_output.stdout);
    assert!(plan_stdout.contains("plan"));
    assert!(
        !extracted_output.exists(),
        "dry-run must not create output directory"
    );

    // 2. Unconfirmed extract prints plan without writing files
    let unconfirmed_output = Command::new(env!("CARGO_BIN_EXE_axvora"))
        .current_dir(workspace_root)
        .arg("service")
        .arg("extract")
        .arg("--output")
        .arg(&extracted_output)
        .arg("catalog")
        .output()?;
    assert!(unconfirmed_output.status.success());
    let unconfirmed_stdout = String::from_utf8_lossy(&unconfirmed_output.stdout);
    assert!(unconfirmed_stdout.contains("--confirm"));
    assert!(
        !extracted_output.exists(),
        "unconfirmed extract must not create output directory"
    );

    // 3. Confirmed extract creates the standalone project and preserves source
    let confirm_output = Command::new(env!("CARGO_BIN_EXE_axvora"))
        .current_dir(workspace_root)
        .arg("service")
        .arg("extract")
        .arg("--confirm")
        .arg("--output")
        .arg(&extracted_output)
        .arg("catalog")
        .output()?;
    assert!(
        confirm_output.status.success(),
        "confirmed extract should succeed: {}",
        String::from_utf8_lossy(&confirm_output.stderr)
    );
    assert!(extracted_output.join("Cargo.toml").is_file());
    assert!(extracted_output.join("axvora.toml").is_file());
    assert!(extracted_output.join("service.toml").is_file());
    assert!(extracted_output.join("src/lib.rs").is_file());
    assert!(
        extracted_output
            .join("src/bin/axvora-extracted.rs")
            .is_file()
    );

    // 4. Safe destructive removal: removing without --confirm prints plan and does not remove
    let remove_unconfirmed = Command::new(env!("CARGO_BIN_EXE_axvora"))
        .current_dir(workspace_root)
        .args(["service", "remove", "catalog"])
        .output()?;
    assert!(remove_unconfirmed.status.success());
    let stdout = String::from_utf8_lossy(&remove_unconfirmed.stdout);
    assert!(stdout.contains("plan"));
    assert!(stdout.contains("--confirm"));
    assert!(
        fs::metadata(workspace_root.join("services/catalog/src/lib.rs")).is_ok(),
        "source must be preserved when removal is not confirmed"
    );

    Ok(())
}
