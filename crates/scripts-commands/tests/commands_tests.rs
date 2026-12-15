/// Every menu option, in order, with the text it asks for (if any).
const EXPECTED: &[(&str, Option<&str>)] = &[
	("Clone: HeroesOfCode's repositories", None),
	("Clone: My repositories", None),
	("Install: Releasor", None),
	("Install: Claude", None),
	("Update: mise", None),
	("Update: Rust", None),
	("Update: Claude", None),
	("Update: Omarchy", None),
	("Releasor", Some("Package name")),
	("Create rust project", Some("Project name")),
	("Exit", None),
];

#[test]
fn registry_matches_expected_labels_and_prompts() {
	let commands = scripts_commands::all();
	let actual: Vec<(&str, Option<&str>)> = commands
		.iter()
		.map(|c| (c.label(), c.input_prompt()))
		.collect();

	assert_eq!(actual, EXPECTED);
}

#[test]
fn only_exit_quits_and_it_is_last() {
	let commands = scripts_commands::all();
	let quitting: Vec<&str> = commands
		.iter()
		.filter(|c| c.quits())
		.map(|c| c.label())
		.collect();

	assert_eq!(quitting, ["Exit"]);
	assert_eq!(commands.last().map(|c| c.label()), Some("Exit"));
}
