use super::{Cli, print_json};
use dort_core::Error;
use dort_core::context::HostContext;
use dort_core::local::LocalConfig;
use std::path::Path;
use std::process::ExitCode;

pub(super) fn check(
    cli: &Cli,
    host: &HostContext,
    local: &LocalConfig,
    manifest: Option<&Path>,
    profiles: &[String],
) -> dort_core::Result<ExitCode> {
    if manifest.is_some() && cli.repo.is_some() {
        return Err(Error::Invalid(
            "choose either --manifest or --repo, not both".into(),
        ));
    }
    let path = if let Some(path) = manifest {
        path.to_owned()
    } else {
        local
            .select_repository(cli.repo.as_deref())?
            .join("dort.toml")
    };
    let report = crate::services::check_manifest(host, local, path, profiles)?;
    if cli.json {
        print_json(&report)?;
    } else {
        println!("Valid manifest: {}", report.manifest.display());
        println!(
            "Profiles: {}",
            report
                .active_profiles
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!(
            "Selected: {} tools, {} files",
            report.selected_tools, report.selected_files
        );
        for capability in &report.unsupported_capabilities {
            println!("Not covered here: {capability}");
        }
        println!("Read-only structural check; live files and installed tools were not inspected.");
    }
    Ok(ExitCode::SUCCESS)
}
