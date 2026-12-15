# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

All tasks are defined in `mise.toml` and run via `mise <task>`:

```sh
mise build       # cargo build
mise release     # cargo build --release
mise cli         # cargo fmt --all, then cargo run (launch the TUI)
mise test        # cargo test
mise check       # cargo check
mise lint        # cargo clippy --all-targets --all-features
mise fmt         # cargo fmt --all -- --check
mise doc         # cargo doc --no-deps
mise changelog   # git cliff -o CHANGELOG.md
```

To run a single test: `cargo test <test_name>`

To add a new menu command from a plain-language description, use the `/add-command` slash command (`.claude/commands/add-command.md`).

## Architecture

This is a CLI tool that presents an interactive menu of developer scripts using [demand](https://github.com/jdx/demand). The selected command is then executed.

The project is a Cargo workspace (root `Cargo.toml` holds `[workspace.package]` version/edition and shared `[workspace.dependencies]`) with three crates under `crates/`:

| Crate | Kind | Contents |
|-------|------|----------|
| `scripts-core` | lib | `AppCommand` trait, the `Simple` command (one fixed program + args) and the `run_in_terminal` / `run_in_dir` helpers |
| `scripts-commands` | lib | `all()` in `lib.rs` returning the ordered list of boxed commands; simple ones are declared inline with `Simple::new`, the rest have their own file (`hoc.rs`, `releasor.rs`, `rust_project.rs`, `exit.rs`) |
| `scripts` | bin | `main.rs` + `app.rs` — the interactive menu |

Dependency direction: `scripts` → `scripts-commands` → `scripts-core`.

**Flow:**
1. `crates/scripts/src/main.rs` — calls `app::run()`.
2. `crates/scripts/src/app.rs` — gets the list from `scripts_commands::all()`, renders a `demand::Select` menu (`show_menu()`), a `demand::Input` prompt if the command has an `input_prompt` (`get_user_input()`), then calls `execute()` on the selected command and returns if `quits()` is true. Labels shaped `Category: Name` are grouped into a submenu by the text before `: ` (`category_of()`), so a new prefix becomes a new category with no change to `app.rs`.
3. `crates/scripts-core/src/lib.rs` — defines the `AppCommand` trait (`label`, `input_prompt`, `execute`, `quits`), `Simple`, and `run_in_terminal` / `run_in_dir`, which fail when the program exits non-zero.
4. `crates/scripts-commands/src/lib.rs` — declares the command modules and `all()`; re-exports `AppCommand`.

**`AppCommand` trait:**
```rust
pub trait AppCommand {
    fn label(&self) -> &str;
    fn input_prompt(&self) -> Option<&str> { None }
    fn execute(&self, input: &str) -> Result<()>;
    fn quits(&self) -> bool { false }
}
```

**Menu items and their indices:**

Labels are grouped by category prefix (`Clone:`, `Install:`, `Update:`, or any other `Something:`) into submenus; standalone commands are unprefixed and listed last.

| Index | Label | Command/Logic |
|-------|-------|---------------|
| 0 | Clone: HeroesOfCode's repositories | `hoc clone` (installs `hoc` first if missing) |
| 1 | Clone: My repositories | `hoc m` (installs `hoc` first if missing) |
| 2 | Install: Releasor | `cargo install releasor` |
| 3 | Install: Claude | `curl -fsSL https://claude.ai/install.sh \| bash` |
| 4 | Update: mise | `brew upgrade mise` |
| 5 | Update: Rust | `rustup update` |
| 6 | Update: Claude | `claude update` |
| 7 | Update: Omarchy | `omarchy-update` |
| 8 | Releasor | `releasor -f <package>` |
| 9 | Create rust project | `cargo new <name>`, runs `rust_files.sh` inside it, removes `.git` |
| 10 | Exit | prints `Bye bye 👋`; `quits()` is true, so the menu loop returns |

`scripts/rust_files.sh` is embedded into the binary via `include_str!` and written to disk at runtime when needed.

## Testing

- `crates/scripts-commands/tests/commands_tests.rs` — one `EXPECTED` table of `(label, prompt)` in menu order, compared with `scripts_commands::all()`; also checks that only `Exit` quits and that it is last.
- `crates/scripts/src/app.rs` — unit tests for `category_of` and `build_top_entries`.
- `crates/scripts-core/src/lib.rs` — unit tests for `run_in_terminal` / `run_in_dir` exit-status handling.

## Code Style

Formatting is enforced via `.rustfmt.toml` (stable rustfmt only): hard tabs, 2-space tab width. Keep imports grouped std / external / crate by hand.
