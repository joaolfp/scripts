use std::{
	path::Path,
	process::{Command, Stdio},
};

use anyhow::{Context, Result, bail};

pub trait AppCommand {
	fn label(&self) -> &str;
	fn input_prompt(&self) -> Option<&str> {
		None
	}
	fn execute(&self, input: &str) -> Result<()>;
	/// Whether the menu should close after this command runs.
	fn quits(&self) -> bool {
		false
	}
}

/// A menu option that runs one fixed program with fixed arguments.
pub struct Simple {
	label: &'static str,
	program: &'static str,
	args: &'static [&'static str],
}

impl Simple {
	pub const fn new(
		label: &'static str,
		program: &'static str,
		args: &'static [&'static str],
	) -> Self {
		Self {
			label,
			program,
			args,
		}
	}
}

impl AppCommand for Simple {
	fn label(&self) -> &str {
		self.label
	}

	fn execute(&self, _input: &str) -> Result<()> {
		run_in_terminal(self.program, self.args)
	}
}

/// Runs a program attached to the current terminal and fails if it exits unsuccessfully.
pub fn run_in_terminal(program: &str, args: &[&str]) -> Result<()> {
	run(Command::new(program).args(args), program)
}

/// Same as [`run_in_terminal`], but runs the program inside `dir`.
pub fn run_in_dir(dir: &Path, program: &str, args: &[&str]) -> Result<()> {
	run(Command::new(program).args(args).current_dir(dir), program)
}

fn run(command: &mut Command, program: &str) -> Result<()> {
	let status = command
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.status()
		.with_context(|| format!("failed to start `{program}`"))?;

	if !status.success() {
		bail!("`{program}` exited with {status}");
	}

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn succeeds_when_program_exits_zero() {
		assert!(run_in_terminal("true", &[]).is_ok());
	}

	#[test]
	fn fails_when_program_exits_non_zero() {
		let err = run_in_terminal("false", &[]).unwrap_err();
		assert!(err.to_string().contains("`false` exited with"));
	}

	#[test]
	fn fails_when_program_is_missing() {
		let err = run_in_terminal("definitely-not-a-real-program", &[]).unwrap_err();
		assert!(err.to_string().contains("failed to start"));
	}

	#[test]
	fn runs_inside_the_given_directory() {
		let dir = std::env::temp_dir();
		assert!(run_in_dir(&dir, "test", &["-d", "."]).is_ok());
		assert!(run_in_dir(&dir.join("missing-dir-for-test"), "true", &[]).is_err());
	}
}
