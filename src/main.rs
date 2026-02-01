use clap::{Parser, Subcommand};
use serde::Serialize;
use spine_tool::{error::Error, get_animations, get_info, get_skins};
use std::process;

/// CLI tool for inspecting Spine .skel binary files
#[derive(Parser)]
#[command(name = "spine-tool")]
#[command(version)]
#[command(about = "CLI tool for inspecting Spine .skel binary files", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Output as JSON
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// List all animations in a skeleton file
    Animations {
        /// Path to the .skel file
        path: String,
    },
    /// List all skins in a skeleton file
    Skins {
        /// Path to the .skel file
        path: String,
    },
    /// Check if a specific animation exists
    HasAnimation {
        /// Path to the .skel file
        path: String,
        /// Name of the animation to check
        animation: String,
    },
    /// Validate multiple animations exist
    Validate {
        /// Path to the .skel file
        path: String,
        /// Comma-separated list of animation names
        #[arg(long)]
        animations: String,
    },
    /// Show skeleton overview (counts, names, etc.)
    Info {
        /// Path to the .skel file
        path: String,
    },
}

#[derive(Serialize)]
struct AnimationsOutput {
    animations: Vec<String>,
}

#[derive(Serialize)]
struct SkinsOutput {
    skins: Vec<String>,
}

/// Map library errors to appropriate exit codes
fn error_to_exit_code(error: &Error) -> i32 {
    match error {
        Error::Io(_) => 2,        // File not found or unreadable
        Error::SpineError(_) => 3, // Parse error
    }
}

/// Print error and exit with appropriate code
fn exit_with_error(error: Error) -> ! {
    eprintln!("{}", error);
    process::exit(error_to_exit_code(&error));
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Animations { path } => {
            let animations = match get_animations(&path) {
                Ok(anims) => anims,
                Err(e) => exit_with_error(e),
            };

            if cli.json {
                let output = AnimationsOutput { animations };
                println!("{}", serde_json::to_string(&output).unwrap());
            } else {
                for anim in animations {
                    println!("{}", anim);
                }
            }
        }

        Commands::Skins { path } => {
            let skins = match get_skins(&path) {
                Ok(sk) => sk,
                Err(e) => exit_with_error(e),
            };

            if cli.json {
                let output = SkinsOutput { skins };
                println!("{}", serde_json::to_string(&output).unwrap());
            } else {
                for skin in skins {
                    println!("{}", skin);
                }
            }
        }

        Commands::HasAnimation { path, animation } => {
            let animations = match get_animations(&path) {
                Ok(anims) => anims,
                Err(e) => exit_with_error(e),
            };

            if animations.contains(&animation) {
                process::exit(0);
            } else {
                process::exit(1);
            }
        }

        Commands::Validate { path, animations } => {
            let found_animations = match get_animations(&path) {
                Ok(anims) => anims,
                Err(e) => exit_with_error(e),
            };

            let requested: Vec<&str> = animations.split(',').map(|s| s.trim()).collect();
            let missing: Vec<&str> = requested
                .iter()
                .filter(|&anim| !found_animations.iter().any(|a| a == anim))
                .copied()
                .collect();

            if missing.is_empty() {
                process::exit(0);
            } else {
                eprintln!("Missing animations: {}", missing.join(", "));
                process::exit(1);
            }
        }

        Commands::Info { path } => {
            let info = match get_info(&path) {
                Ok(i) => i,
                Err(e) => exit_with_error(e),
            };

            if cli.json {
                println!("{}", serde_json::to_string(&info).unwrap());
            } else {
                println!("Skeleton: {}", path);
                println!("Bones: {}", info.bone_count);
                println!("Slots: {}", info.slot_count);
                println!("Skins: {}", info.skins.len());
                for skin in &info.skins {
                    println!("  - {}", skin);
                }
                println!("Animations: {}", info.animations.len());
                for anim in &info.animations {
                    println!("  - {}", anim);
                }
                if !info.events.is_empty() {
                    println!("Events: {}", info.events.len());
                    for event in &info.events {
                        println!("  - {}", event);
                    }
                }
            }
        }
    }
}
