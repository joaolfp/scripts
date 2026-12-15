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

		let command = &commands[selected];
		if let Err(e) = command.execute(&input) {
			eprintln!("Error: {e:?}");
		}

		if command.quits() {
			return Ok(());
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

enum TopEntry<'a> {
	Direct(usize),
	Category(&'a str, Vec<usize>),
}

/// The category of a label written as `Category: Name`, e.g. `Update` for `Update: Rust`.
fn category_of(label: &str) -> Option<&str> {
	label
		.split_once(": ")
		.map(|(category, _)| category)
		.filter(|category| !category.is_empty())
}

/// Groups commands that share a category into one entry, kept at the position of the first one.
fn build_top_entries(commands: &[Box<dyn AppCommand>]) -> Vec<TopEntry<'_>> {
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

#[cfg(test)]
mod tests {
	use anyhow::Result;

	use super::*;

	struct Fake(&'static str);

	impl AppCommand for Fake {
		fn label(&self) -> &str {
			self.0
		}

		fn execute(&self, _input: &str) -> Result<()> {
			Ok(())
		}
	}

	fn commands(labels: &[&'static str]) -> Vec<Box<dyn AppCommand>> {
		labels
			.iter()
			.map(|label| Box::new(Fake(label)) as Box<dyn AppCommand>)
			.collect()
	}

	#[test]
	fn category_comes_from_label_prefix() {
		assert_eq!(category_of("Update: Rust"), Some("Update"));
		assert_eq!(category_of("Remove: Node"), Some("Remove"));
		assert_eq!(category_of("Create rust project"), None);
		assert_eq!(category_of(": nothing"), None);
	}

	#[test]
	fn groups_commands_by_category() {
		let commands = commands(&[
			"Clone: A",
			"Update: B",
			"Clone: C",
			"Releasor",
			"Remove: D",
			"Exit",
		]);

		let entries: Vec<String> = build_top_entries(&commands)
			.iter()
			.map(|entry| match entry {
				TopEntry::Direct(index) => format!("{index}"),
				TopEntry::Category(name, indices) => format!("{name}{indices:?}"),
			})
			.collect();

		assert_eq!(entries, ["Clone[0, 2]", "Update[1]", "3", "Remove[4]", "5"]);
	}
}
