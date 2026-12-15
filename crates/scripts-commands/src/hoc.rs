use std::{io::ErrorKind, process::Command};

use anyhow::Result;
use scripts_core::{AppCommand, run_in_terminal};

const HOC_REPO: &str = "https://github.com/heroesofcode/heroesofcode-git";

/// A menu option that runs `hoc`, installing it first via cargo if it is missing.
pub struct Hoc {
	label: &'static str,
	args: &'static [&'static str],
}

impl Hoc {
	pub const fn new(label: &'static str, args: &'static [&'static str]) -> Self {
		Self { label, args }
	}
}

impl AppCommand for Hoc {
	fn label(&self) -> &str {
		self.label
	}

	fn execute(&self, _input: &str) -> Result<()> {
		if !is_installed() {
			println!("hoc not found, installing from {HOC_REPO}...");
			run_in_terminal("cargo", &["install", "--git", HOC_REPO])?;
		}

		run_in_terminal("hoc", self.args)
	}
}

fn is_installed() -> bool {
	match Command::new("hoc").arg("--version").output() {
		Ok(_) => true,
		Err(err) => err.kind() != ErrorKind::NotFound,
	}
}
