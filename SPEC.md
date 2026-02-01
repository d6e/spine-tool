# spine-tool

CLI tool for inspecting Spine animation files.

## Problem

Spine skeleton files (.skel) are binary and hard to inspect. When debugging animation errors like "Can not find animation: attack", we need to quickly check what animations a skeleton actually contains.

Currently we have to:
1. Write a test that loads the skeleton in Godot
2. Run the test
3. Parse the output

This is slow and error-prone. Agents making fixes can't easily verify animation names exist.

## Goals

1. List all animations in a .skel file
2. List all skins in a .skel file
3. Validate that expected animations exist
4. Fast, standalone CLI (no Godot required)

## Usage

```bash
# List animations
spine-tool animations path/to/skeleton.skel
# Output:
# attack
# die
# hurt
# idle_loop
# special

# List skins
spine-tool skins path/to/skeleton.skel

# Check if animation exists (exit 0 if yes, 1 if no)
spine-tool has-animation path/to/skeleton.skel attack

# Validate multiple animations exist
spine-tool validate path/to/skeleton.skel --animations attack,die,hurt,idle_loop

# JSON output
spine-tool animations path/to/skeleton.skel --json
```

## Spine Binary Format

Spine .skel files use a custom binary format. Key resources:
- https://github.com/EsotericSoftware/spine-runtimes (official runtimes)
- The format is versioned; we need to support Spine 4.1+

### Binary Structure (simplified)

1. Header with version info
2. Skeleton data (bones, slots, etc.)
3. Animations section:
   - Animation count (varint)
   - For each animation:
     - Name (string)
     - Duration
     - Timelines...

### Parsing Strategy

Option A: Port spine-rs or use existing Rust crate
- Check crates.io for spine parsers

Option B: Minimal parser
- Only parse enough to extract animation/skin names
- Skip timeline data we don't need

Option C: Use spine-c via FFI
- Most accurate but adds complexity

Recommend: Start with Option B (minimal parser), fall back to A if format is too complex.

## Implementation Plan

1. Parse .skel header to get version
2. Skip to animations section
3. Read animation count and names
4. Similarly for skins

## Future Extensions

- Parse .atlas files for sprite regions
- Diff two skeleton files
- Export to JSON for debugging
- Integration with Sentry to auto-identify which skeleton caused an error
