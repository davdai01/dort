//! Result text for removing one generated file mapping.
use dort_core::manifest_edit::FileRemoval;
use std::path::Path;

pub const CONFIRMATION_LABEL: &str = "Delete generated file";

pub fn outcome(removal: &FileRemoval, backup: &Path) -> String {
    let mut text = format!("Deleted generated file mapping {:?}.", removal.id);
    text.push_str(&format!("\nDeployed file: {:?}", removal.destination));
    if let Some(template) = &removal.template {
        text.push_str(&format!("\nTemplate file: {template:?}"));
    }
    text.push_str(
        "\nThe mapping left dort.toml. The Home file, the template file and the deployment record stay. Adding this mapping again finds the deployed file.",
    );
    text.push_str(&format!("\nPrivate backup: {backup:?}"));
    super::presentation::safe(&text)
}
