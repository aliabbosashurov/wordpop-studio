//! Writes the built-in templates and components as JSON into
//! `assets/templates/` so the format is documented by real examples.
//!
//! `cargo run -p wordpop-project --example export_builtins`

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/templates");
    std::fs::create_dir_all(&root)?;
    for t in wordpop_project::builtin::templates::all() {
        let file = root.join(format!("{}.json", t.id.trim_start_matches("builtin.")));
        std::fs::write(&file, serde_json::to_string_pretty(&t)?)?;
        println!("wrote {}", file.display());
    }
    let components = wordpop_project::builtin::components::all();
    let file = root.join("components.json");
    std::fs::write(&file, serde_json::to_string_pretty(&components)?)?;
    println!("wrote {}", file.display());
    Ok(())
}
