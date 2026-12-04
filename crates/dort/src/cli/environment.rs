use super::tools::declared_tools;
use super::{Cli, EnvironmentCommand, approve, print_git_json};
use dort_core::context::HostContext;
use dort_core::local::LocalConfig;
use std::process::ExitCode;

pub(super) fn run(
    cli: &Cli,
    host: &HostContext,
    local: &LocalConfig,
    command: &EnvironmentCommand,
) -> dort_core::Result<ExitCode> {
    let (profiles, preview_only, resume) = match command {
        EnvironmentCommand::Check(args) => {
            return declared_tools(cli, host, args, false, true);
        }
        EnvironmentCommand::Abandon => {
            let root = local.select_repository(cli.repo.as_deref())?;
            let preview = dort_core::environment::AbandonPreview::prepare(host, &root)?;
            if !cli.json {
                println!("{}", crate::services::presentation::safe(&preview.human()));
            }
            if cli.dry_run {
                if cli.json {
                    print_git_json(&preview)?;
                }
            } else {
                approve(cli)?;
                let run = preview.approve().execute(host)?;
                if cli.json {
                    print_git_json(&run)?;
                } else {
                    println!("{}", crate::services::presentation::safe(&run.human()));
                }
            }
            return Ok(ExitCode::SUCCESS);
        }
        EnvironmentCommand::Plan { profiles } => (profiles, true, false),
        EnvironmentCommand::Apply { profiles } => (profiles, false, false),
        EnvironmentCommand::Resume { profiles } => (profiles, false, true),
    };
    let root = local.select_repository(cli.repo.as_deref())?;
    let preview = dort_core::environment::Preview::prepare(host, &root, profiles, resume)?;
    if !cli.json {
        print!("{}", crate::services::presentation::safe(&preview.human()));
    }
    let blocked = preview.blocked();
    if preview_only || cli.dry_run || blocked {
        if cli.json {
            print_git_json(&preview.review())?;
        }
        return Ok(ExitCode::from(if blocked { 4 } else { 0 }));
    }
    approve(cli)?;
    let run = preview.approve()?.execute(host, |_| Ok(()))?;
    if cli.json {
        print_git_json(&run)?;
    } else {
        println!("{}", crate::services::presentation::safe(&run.human()));
    }
    Ok(ExitCode::from(if run.complete() { 0 } else { 4 }))
}
