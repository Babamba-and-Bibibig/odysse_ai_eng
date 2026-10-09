//! CLI composition for one explicit Bootstrap-owned project profile.

use std::error::Error;
use std::ffi::OsStr;

use ody_report_runtime::project_profile::{ProjectConnectDisposition, connect_project};

use crate::project_context::resolve_project_roots;
use crate::{CliOptions, json_string};

type CliResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub(crate) fn run(command: &str, args: &[String]) -> CliResult<()> {
    match command {
        "connect" => connect(args),
        _ => Err(format!("unsupported project command: {command:?}").into()),
    }
}

fn connect(args: &[String]) -> CliResult<()> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["repo-root", "project-name"])?;
    let supplied_root = options.required("repo-root")?;
    let project_name = options.required("project-name")?;
    let roots = resolve_project_roots(supplied_root)?;
    let bootstrap_root = roots.bootstrap_root().as_path();
    if OsStr::new(supplied_root) != bootstrap_root.as_os_str() {
        return Err(format!(
            "--repo-root must exactly equal the verified canonical BootstrapRoot: {}",
            bootstrap_root.display()
        )
        .into());
    }
    let disposition = connect_project(bootstrap_root, project_name)?;
    let disposition = match disposition {
        ProjectConnectDisposition::Connected => "Connected",
        ProjectConnectDisposition::AlreadyConnected => "AlreadyConnected",
    };
    println!(
        "{{\"disposition\":{},\"project_name\":{}}}",
        json_string(disposition),
        json_string(project_name),
    );
    Ok(())
}
