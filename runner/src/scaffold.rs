//! `runner new <day>` – creates a new day crate from the template.
//! The workspace picks it up automatically (`members = ["day*"]`).

use std::path::Path;

const MAIN_TEMPLATE: &str = r#"use aoc::timed;

aoc::main!(part1, part2);

fn part1(input: &str) -> u64 {
    let _lines = parse(input);
    todo!()
}

fn part2(input: &str) -> u64 {
    let _lines = parse(input);
    todo!()
}

/// Every function annotated with `#[timed]` shows up in the timing tree.
/// For ad-hoc sections use `aoc::time("label", || ...)` or `let _s = aoc::span("label");`.
#[timed]
fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
"#;

pub fn create(root: &Path, day: u32) -> Result<(), String> {
    if !(1..=25).contains(&day) {
        return Err(format!("day must be between 1 and 25, got {day}"));
    }
    let name = format!("day{day:02}");
    let dir = root.join(&name);
    if dir.exists() {
        return Err(format!("{name} already exists"));
    }

    let cargo_toml = format!(
        "[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n\n[dependencies]\naoc.workspace = true\n"
    );
    let write = |path: &Path, content: &str| {
        std::fs::write(path, content).map_err(|e| format!("failed to write {}: {e}", path.display()))
    };
    std::fs::create_dir_all(dir.join("src")).map_err(|e| format!("failed to create {name}: {e}"))?;
    write(&dir.join("Cargo.toml"), &cargo_toml)?;
    write(&dir.join("src/main.rs"), MAIN_TEMPLATE)?;
    write(&dir.join("data.txt"), "")?;

    println!("created {name}/ – paste your input into {name}/data.txt");
    println!("run it with: cargo run -p {name} --release");
    Ok(())
}
