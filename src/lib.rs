pub mod error;

use error::{Error, Result};
use rusty_spine::{Atlas, SkeletonBinary, SkeletonData};
use std::path::Path;
use std::sync::Arc;

/// Information extracted from a Spine skeleton file.
#[derive(Debug, Clone, serde::Serialize)]
pub struct SkeletonInfo {
    pub bone_count: usize,
    pub slot_count: usize,
    pub animations: Vec<String>,
    pub skins: Vec<String>,
    pub events: Vec<String>,
}

/// Load skeleton data from a .skel file.
///
/// This function requires a .atlas file with the same base name as the .skel file.
/// If no atlas file is found, it returns an error. Using a dummy atlas causes
/// segfaults when the skeleton references texture regions that don't exist.
fn load_skeleton_data<P: AsRef<Path>>(path: P) -> Result<SkeletonData> {
    let path_ref = path.as_ref();

    // Pre-check if the .skel file exists to return proper IO error (exit code 2)
    if !path_ref.exists() {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Skeleton file not found: {}", path_ref.display()),
        )));
    }

    // Find the corresponding .atlas file (required)
    let parent = path_ref.parent().unwrap_or(Path::new(""));
    let stem = path_ref.file_stem().ok_or_else(|| {
        Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Invalid skeleton file path: no file stem",
        ))
    })?;

    let atlas_path = parent.join(format!("{}.atlas", stem.to_string_lossy()));
    if !atlas_path.exists() {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Atlas file not found: {}", atlas_path.display()),
        )));
    }

    // Load the real atlas from file
    let atlas_data = std::fs::read_to_string(&atlas_path).map_err(Error::Io)?;
    let atlas_dir = parent.to_str().unwrap_or("");
    let atlas = Atlas::new(atlas_data.as_bytes(), atlas_dir)
        .map(Arc::new)
        .map_err(|e| Error::SpineError(format!("Failed to load atlas: {:?}", e)))?;

    let skeleton_binary = SkeletonBinary::new(atlas);

    skeleton_binary
        .read_skeleton_data_file(path)
        .map_err(|e| Error::SpineError(format!("Failed to load skeleton data: {:?}", e)))
}

/// Get a list of all animation names in a skeleton file.
pub fn get_animations<P: AsRef<Path>>(path: P) -> Result<Vec<String>> {
    let skeleton_data = load_skeleton_data(path)?;

    Ok(skeleton_data
        .animations()
        .map(|anim| anim.name().to_string())
        .collect())
}

/// Get a list of all skin names in a skeleton file.
pub fn get_skins<P: AsRef<Path>>(path: P) -> Result<Vec<String>> {
    let skeleton_data = load_skeleton_data(path)?;

    Ok(skeleton_data
        .skins()
        .map(|skin| skin.name().to_string())
        .collect())
}

/// Get comprehensive information about a skeleton file.
pub fn get_info<P: AsRef<Path>>(path: P) -> Result<SkeletonInfo> {
    let skeleton_data = load_skeleton_data(path)?;

    let animations: Vec<String> = skeleton_data
        .animations()
        .map(|anim| anim.name().to_string())
        .collect();

    let skins: Vec<String> = skeleton_data
        .skins()
        .map(|skin| skin.name().to_string())
        .collect();

    // Note: rusty_spine 0.8 provides events_count() but doesn't expose
    // an events() iterator or event_at_index() method. We return an empty
    // vector for now. If event names are needed in the future, we can access
    // them via the C API (rusty_spine::c).
    let events: Vec<String> = Vec::new();

    Ok(SkeletonInfo {
        bone_count: skeleton_data.bones_count(),
        slot_count: skeleton_data.slots_count(),
        animations,
        skins,
        events,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skel_file_not_found() {
        let result = get_info("nonexistent.skel");
        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            Error::Io(ref io_err) => {
                assert_eq!(io_err.kind(), std::io::ErrorKind::NotFound);
                assert!(io_err.to_string().contains("Skeleton file not found"));
            }
            _ => panic!("Expected IO error, got: {:?}", err),
        }
    }

    #[test]
    fn test_atlas_file_not_found() {
        // Create a temporary .skel file without an atlas
        use std::fs;
        let temp_skel = "/tmp/test_no_atlas.skel";
        fs::write(temp_skel, b"dummy content").expect("failed to write test file");

        let result = get_info(temp_skel);
        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            Error::Io(ref io_err) => {
                assert_eq!(io_err.kind(), std::io::ErrorKind::NotFound);
                assert!(io_err.to_string().contains("Atlas file not found"));
            }
            _ => panic!("Expected IO error for missing atlas, got: {:?}", err),
        }

        // Clean up
        fs::remove_file(temp_skel).ok();
    }
}
