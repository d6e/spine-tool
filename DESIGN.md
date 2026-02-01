# Design: spine-tool

## Overview

CLI tool for inspecting Spine .skel binary files to extract animation and skin names without requiring Godot or the full Spine runtime.

## Goals

- List all animations in a .skel file
- List all skins in a .skel file
- Validate that expected animations/skins exist (for CI)
- Provide a quick overview of skeleton contents for debugging
- Fast, standalone binary

## Non-Goals

- Exposing timeline data, bone transforms, or attachment details
- Modifying .skel files
- Supporting Spine versions before 4.1
- Rendering or previewing animations

## Requirements

### Functional Requirements

1. **animations command**: Print all animation names, one per line
2. **skins command**: Print all skin names, one per line
3. **has-animation command**: Exit 0 if animation exists, 1 if not
4. **validate command**: Check multiple animations exist, exit 0 if all found, 1 if any missing
5. **info command**: Dump skeleton overview (counts, all names) for debugging
6. **--json flag**: Output as JSON instead of plain text

### Non-Functional Requirements

- **Performance**: Parse a typical .skel file in <10ms
- **Compatibility**: Support Spine 4.2 binary format (4.1 may work, needs testing)

## CLI Interface

```
spine-tool <COMMAND> [OPTIONS]

Commands:
  animations      List all animations in a skeleton file
  skins           List all skins in a skeleton file
  has-animation   Check if a specific animation exists
  validate        Validate multiple animations exist
  info            Show skeleton overview (counts, names, etc.)

Options:
  --json          Output as JSON
  --version       Print version
  --help          Print help
```

### Command Details

```bash
# List animations (one per line)
spine-tool animations path/to/skeleton.skel

# List animations as JSON
spine-tool animations path/to/skeleton.skel --json
# Output: {"animations":["attack","die","idle"]}

# List skins
spine-tool skins path/to/skeleton.skel

# Check single animation (exit code only)
spine-tool has-animation path/to/skeleton.skel attack

# Validate multiple animations
spine-tool validate path/to/skeleton.skel --animations attack,die,idle
# On failure, prints missing to stderr:
# Missing animations: attack_special, death_alt

# Show skeleton overview
spine-tool info path/to/skeleton.skel
# Output:
# Skeleton: skeleton.skel
# Bones: 45
# Slots: 32
# Skins: 3
#   - default
#   - skin_red
#   - skin_blue
# Animations: 5
#   - attack
#   - die
#   - hurt
#   - idle_loop
#   - special
# Events: 2
#   - footstep
#   - hit

# JSON format
spine-tool info path/to/skeleton.skel --json
# Output: {"bones":45,"slots":32,"skins":["default",...],"animations":[...],"events":[...]}
```

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success (or animation found for has-animation/validate) |
| 1 | Animation not found, or validation failed |
| 2 | File not found or unreadable |
| 3 | Parse error (malformed or unsupported .skel file) |

## Architecture

### Parsing Strategy: rusty_spine

We use the [rusty_spine](https://crates.io/crates/rusty_spine) crate rather than implementing a custom parser:

- Transpiled from official Spine C runtime, proven correct
- Supports Spine 4.2 binary format
- Handles all format complexity (varints, string tables, versioning)
- Maintained by others when format changes

rusty_spine can load `SkeletonData` from binary files and provides access to animation and skin names without requiring atlas data for our use case.

### Module Structure

```
src/
  main.rs           # CLI entry point, argument parsing
  lib.rs            # Public API: load_skeleton(), get_animations(), get_skins()
  error.rs          # Error types wrapping rusty_spine errors
```

### Data Flow

```
.skel file
    |
    v
[rusty_spine::SkeletonBinary] -- parses binary format
    |
    v
[rusty_spine::SkeletonData] -- full skeleton data
    |
    v
[lib.rs] -- extracts animation/skin names
    |
    v
[CLI] -- formats output (plain text or JSON)
```

### Key Types

```rust
pub struct SkeletonInfo {
    pub bone_count: usize,
    pub slot_count: usize,
    pub animations: Vec<String>,
    pub skins: Vec<String>,
    pub events: Vec<String>,
}

pub enum Error {
    Io(std::io::Error),
    SpineError(String),  // Wraps rusty_spine errors
}
```

## Security Considerations

| Risk | Mitigation |
|------|------------|
| Malformed .skel file | rusty_spine handles parsing; we wrap errors gracefully |
| Path traversal | Not applicable (read-only, user provides path) |
| Denial of service (huge file) | Rely on rusty_spine's parsing limits |

All operations return `Result` with descriptive errors rather than panicking.

## Edge Cases and Error Handling

| Scenario | Handling |
|----------|----------|
| File not found | Exit 2 with "File not found: path" |
| Malformed .skel file | Exit 3 with rusty_spine error message |
| Unsupported Spine version | Exit 3 with rusty_spine error message |
| No animations | Exit 0, print nothing (or empty JSON array) |
| has-animation with empty name | Exit 1 (no animation has empty name) |

## Dependencies

```toml
[dependencies]
rusty_spine = "0.8"              # Spine runtime, binary parsing
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
```

- **rusty_spine**: Spine runtime for parsing .skel binary files
- **clap**: CLI argument parsing with derive macros
- **serde/serde_json**: JSON output serialization
- **thiserror**: Ergonomic error type definitions

## Testing Strategy

### Unit Tests

- Error wrapping and conversion
- JSON output formatting

### Integration Tests

- Parse known .skel files and verify animation/skin lists
- Test each CLI command with expected output
- Test error cases (missing file, bad format)

### Test Data

Copy .skel files from Spine projects for realistic integration tests.

## Open Questions

None remaining.

## Resolved Decisions

- **Parser**: Use rusty_spine crate (not custom parser) for reliability and maintainability
- **Feature scope**: Keep individual commands minimal; add `info` command for full exploration
- **Test data source**: Copy .skel files from Spine projects for integration tests
- **Distribution**: Published to GitHub with release binaries

## Implementation Notes

- rusty_spine may require an empty/dummy atlas for initialization; need to verify API
- Expose as library (`lib.rs`) for programmatic use in other Rust tools
- Version detection delegated to rusty_spine; we report its errors
- Note: rusty_spine officially supports 4.2; 4.1 compatibility needs verification
