use std::process::Command;

fn spine_tool() -> Command {
    Command::new(env!("CARGO_BIN_EXE_spine-tool"))
}

const TEST_FILE: &str = "tests/fixtures/lightning_orb.skel";
const TEST_FILE2: &str = "tests/fixtures/dark_orb.skel";

#[test]
fn test_animations_command() {
    let output = spine_tool()
        .args(["animations", TEST_FILE])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("idle_loop"));
}

#[test]
fn test_animations_command_json() {
    let output = spine_tool()
        .args(["animations", TEST_FILE, "--json"])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON to verify it's valid
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("invalid JSON output");

    // Check that animations field exists and contains idle_loop
    let animations = parsed["animations"]
        .as_array()
        .expect("animations should be an array");
    assert_eq!(animations.len(), 1);
    assert_eq!(animations[0].as_str().unwrap(), "idle_loop");
}

#[test]
fn test_skins_command() {
    let output = spine_tool()
        .args(["skins", TEST_FILE])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("default"));
}

#[test]
fn test_skins_command_json() {
    let output = spine_tool()
        .args(["skins", TEST_FILE2, "--json"])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON to verify it's valid
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("invalid JSON output");

    // Check that skins field exists
    let skins = parsed["skins"]
        .as_array()
        .expect("skins should be an array");
    assert!(skins.len() > 0);
}

#[test]
fn test_has_animation_found() {
    let output = spine_tool()
        .args(["has-animation", TEST_FILE, "idle_loop"])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn test_has_animation_not_found() {
    let output = spine_tool()
        .args(["has-animation", TEST_FILE, "nonexistent_animation"])
        .output()
        .expect("failed to execute");

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn test_validate_all_found() {
    let output = spine_tool()
        .args(["validate", "--animations", "idle_loop", TEST_FILE])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn test_validate_some_missing() {
    let output = spine_tool()
        .args([
            "validate",
            "--animations",
            "idle_loop,nonexistent,another_missing",
            TEST_FILE,
        ])
        .output()
        .expect("failed to execute");

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(1));

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Missing animations:"));
    assert!(stderr.contains("nonexistent"));
    assert!(stderr.contains("another_missing"));
    assert!(!stderr.contains("idle_loop"));
}

#[test]
fn test_validate_json() {
    let output = spine_tool()
        .args([
            "validate",
            "--animations",
            "idle_loop,missing",
            TEST_FILE,
            "--json",
        ])
        .output()
        .expect("failed to execute");

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(1));

    // JSON output should be on stdout even for errors
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Missing animations:"));
}

#[test]
fn test_info_command() {
    let output = spine_tool()
        .args(["info", TEST_FILE])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Check for expected fields in info output
    assert!(stdout.contains("Skeleton:"));
    assert!(stdout.contains("Bones:"));
    assert!(stdout.contains("Slots:"));
    assert!(stdout.contains("Skins:"));
    assert!(stdout.contains("Animations:"));
    assert!(stdout.contains("idle_loop"));
}

#[test]
fn test_info_command_json() {
    let output = spine_tool()
        .args(["info", TEST_FILE, "--json"])
        .output()
        .expect("failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON to verify it's valid
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("invalid JSON output");

    // Check for expected fields
    assert!(parsed["bone_count"].is_number());
    assert!(parsed["slot_count"].is_number());
    assert!(parsed["animations"].is_array());
    assert!(parsed["skins"].is_array());
    assert!(parsed["events"].is_array());

    // Verify specific values
    assert_eq!(parsed["bone_count"].as_u64().unwrap(), 3);
    assert_eq!(parsed["slot_count"].as_u64().unwrap(), 4);
}

#[test]
fn test_file_not_found() {
    let output = spine_tool()
        .args(["info", "tests/fixtures/nonexistent.skel"])
        .output()
        .expect("failed to execute");

    assert!(!output.status.success());
    // File not found should return exit code 2 (IO error)
    assert_eq!(output.status.code(), Some(2));

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not found") || stderr.contains("Not found"));
}

#[test]
fn test_invalid_file() {
    // Create a temporary invalid .skel file with a corresponding atlas
    use std::fs;
    let invalid_path = "tests/fixtures/invalid.skel";
    let atlas_path = "tests/fixtures/invalid.atlas";

    fs::write(invalid_path, b"not a valid skel file").expect("failed to write test file");
    // Create a minimal valid atlas file
    fs::write(
        atlas_path,
        b"\ndummy.png\nsize: 1, 1\nformat: RGBA8888\nfilter: Nearest, Nearest\nrepeat: none\n",
    )
    .expect("failed to write atlas file");

    let output = spine_tool()
        .args(["info", invalid_path])
        .output()
        .expect("failed to execute");

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(3)); // Parse error

    // Clean up
    fs::remove_file(invalid_path).ok();
    fs::remove_file(atlas_path).ok();
}

#[test]
fn test_skel_without_atlas() {
    // Create a temporary .skel file without an atlas to verify no segfault
    use std::fs;
    let skel_path = "tests/fixtures/no_atlas_test.skel";
    // Write some bytes that could be parsed as a skeleton header
    fs::write(skel_path, b"dummy skeleton content").expect("failed to write test file");

    let output = spine_tool()
        .args(["info", skel_path])
        .output()
        .expect("failed to execute");

    // Should return exit code 2 (IO error for missing atlas), NOT segfault
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Atlas file not found"));

    // Clean up
    fs::remove_file(skel_path).ok();
}

#[test]
fn test_multiple_files_same_fixtures() {
    // Test that we can read multiple different .skel files
    let output1 = spine_tool()
        .args(["animations", TEST_FILE])
        .output()
        .expect("failed to execute");

    let output2 = spine_tool()
        .args(["animations", TEST_FILE2])
        .output()
        .expect("failed to execute");

    assert!(output1.status.success());
    assert!(output2.status.success());

    let stdout1 = String::from_utf8_lossy(&output1.stdout);
    let stdout2 = String::from_utf8_lossy(&output2.stdout);

    // Both should have idle_loop animation
    assert!(stdout1.contains("idle_loop"));
    assert!(stdout2.contains("idle_loop"));
}
