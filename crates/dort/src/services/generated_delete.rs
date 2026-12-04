use dort_core::{
    Result,
    context::HostContext,
    local::LocalConfig,
    manifest_edit::{Change, FileRemoval, Preview},
};
use std::path::{Path, PathBuf};

pub const CONFIRMATION_LABEL: &str = "Delete generated file";

pub struct Review {
    pub repository: PathBuf,
    pub preview: Preview,
}

pub fn review(host: &HostContext, repository: Option<&Path>, id: &str) -> Result<Review> {
    let repository = LocalConfig::load(host)?.select_repository(repository)?;
    let preview = Preview::prepare(host, &repository, &Change::DeleteFile { id: id.into() })?;
    Ok(Review {
        repository,
        preview,
    })
}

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
