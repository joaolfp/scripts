mod exit;
mod hoc;
mod releasor;
mod rust_project;

pub use scripts_core::AppCommand;
use scripts_core::Simple;

use crate::{exit::Exit, hoc::Hoc, releasor::Releasor, rust_project::CreateRustProject};

pub fn all() -> Vec<Box<dyn AppCommand>> {
	vec![
		Box::new(Hoc::new("Clone: HeroesOfCode's repositories", &["clone"])),
		Box::new(Hoc::new("Clone: My repositories", &["m"])),
		Box::new(Simple::new(
			"Install: Releasor",
			"cargo",
			&["install", "releasor"],
		)),
		Box::new(Simple::new(
			"Install: Claude",
			"bash",
			&["-c", "curl -fsSL https://claude.ai/install.sh | bash"],
		)),
		Box::new(Simple::new("Update: mise", "brew", &["upgrade", "mise"])),
		Box::new(Simple::new("Update: Rust", "rustup", &["update"])),
		Box::new(Simple::new("Update: Claude", "claude", &["update"])),
		Box::new(Simple::new("Update: Omarchy", "omarchy-update", &[])),
		Box::new(Releasor),
		Box::new(CreateRustProject),
		Box::new(Exit),
	]
}
