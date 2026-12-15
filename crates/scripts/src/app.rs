use anyhow::Result;
use demand::{DemandOption, Input, Select, Theme};
use scripts_core::AppCommand;

pub fn run() -> Result<()> {
	let commands = scripts_commands::all();

	loop {
		let selected = match interruptible(show_menu(&commands))? {
			Some(selected) => selected,
			None => return Ok(()),
		};

		let input = match interruptible(get_user_input(&*commands[selected]))? {
			Some(input) => input,
			None => return Ok(()),
		};

		if let Err(e) = commands[selected].execute(&input) {
			eprintln!("Error: {e:?}");
		}
	}
}

/// Maps a Ctrl-C interruption to `Ok(None)` so the caller can exit cleanly, while any other error is propagated.
fn interruptible<T>(result: Result<T>) -> Result<Option<T>> {
	match result {
		Ok(value) => Ok(Some(value)),
		Err(e)
			if e
				.downcast_ref::<std::io::Error>()
				.is_some_and(|e| e.kind() == std::io::ErrorKind::Interrupted) =>
		{
			Ok(None)
		}
		Err(e) => Err(e),
	}
}

enum TopEntry {
	Direct(usize),
	Category(&'static str, Vec<usize>),
}

fn category_of(label: &str) -> Option<&'static str> {
	if label.starts_with("Clone:") {
		Some("Clone")
	} else if label.starts_with("Install:") {
		Some("Install")
	} else if label.starts_with("Update:") {
		Some("Update")
	} else {
		None
	}
}

fn build_top_entries(commands: &[Box<dyn AppCommand>]) -> Vec<TopEntry> {
	let mut entries: Vec<TopEntry> = Vec::new();

	for (index, command) in commands.iter().enumerate() {
		match category_of(command.label()) {
			Some(category) => match entries
				.iter_mut()
				.find(|entry| matches!(entry, TopEntry::Category(name, _) if *name == category))
			{
				Some(TopEntry::Category(_, indices)) => indices.push(index),
				_ => entries.push(TopEntry::Category(category, vec![index])),
			},
			None => entries.push(TopEntry::Direct(index)),
		}
	}

	entries
}

fn select_from(prompt: &str, labels: &[&str]) -> Result<usize> {
	let theme = Theme::dracula();
	let options = labels
		.iter()
		.enumerate()
		.map(|(index, label)| DemandOption::with_label(*label, index))
		.collect();

	Select::new(prompt)
		.theme(&theme)
		.options(options)
		.run()
		.map_err(Into::into)
}

pub fn show_menu(commands: &[Box<dyn AppCommand>]) -> Result<usize> {
	let entries = build_top_entries(commands);
	let labels: Vec<&str> = entries
		.iter()
		.map(|entry| match entry {
			TopEntry::Direct(index) => commands[*index].label(),
			TopEntry::Category(name, _) => name,
		})
		.collect();

	let selection = select_from("Scripts Menu", &labels)?;

	match &entries[selection] {
		TopEntry::Direct(index) => Ok(*index),
		TopEntry::Category(name, indices) => {
			let sub_labels: Vec<&str> = indices.iter().map(|&i| commands[i].label()).collect();
			let sub_selection = select_from(name, &sub_labels)?;
			Ok(indices[sub_selection])
		}
	}
}

pub fn get_user_input(command: &dyn AppCommand) -> Result<String> {
	let Some(prompt) = command.input_prompt() else {
		return Ok(String::new());
	};

	let theme = Theme::dracula();
	let input = Input::new(prompt)
		.theme(&theme)
		.validation(|value| {
			if value.trim().is_empty() {
				Err("Value cannot be empty")
			} else {
				Ok(())
			}
		})
		.run()?;

	Ok(input)
}
