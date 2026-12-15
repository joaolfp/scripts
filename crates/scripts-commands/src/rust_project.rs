use std::{env, fs};

use anyhow::Result;
use scripts_core::{AppCommand, run_in_dir, run_in_terminal};

const RUST_FILES_SCRIPT: &str = include_str!("../../../scripts/rust_files.sh");

pub struct CreateRustProject;

impl AppCommand for CreateRustProject {
	fn label(&self) -> &str {
		"Create rust project"
	}

	fn input_prompt(&self) -> Option<&str> {
		Some("Project name")
	}

	fn execute(&self, project_name: &str) -> Result<()> {
		run_in_terminal("cargo", &["new", project_name])?;

		let project_dir = env::current_dir()?.join(project_name);
		let script = project_dir.join("rust_files.sh");
		fs::write(&script, RUST_FILES_SCRIPT)?;
		let result = run_in_dir(&project_dir, "bash", &["rust_files.sh"]);
		fs::remove_file(&script)?;
		result?;

		let git_dir = project_dir.join(".git");
		if git_dir.exists() {
			fs::remove_dir_all(git_dir)?;
		}

		Ok(())
	}
}
