# scripts

An interactive terminal menu for the developer scripts I run every day: cloning repositories, installing and updating tools, publishing releases and starting new Rust projects. Pick an option with the arrow keys and press Enter to run it.

> Built for personal use, but contributions are welcome.

## Installation

With Rust installed:

```sh
cargo install --git https://github.com/joaolfp/scripts
```

On a fresh Mac, [`scripts/setup_mac.sh`](scripts/setup_mac.sh) installs Rust through rustup and then installs `scripts`:

```sh
./scripts/setup_mac.sh
```

### Docker

```sh
docker build -t scripts .
docker run -it --rm scripts
```

## Usage

```sh
scripts
```

## Commands

| Menu option | What it runs |
|-------------|--------------|
| Clone: HeroesOfCode's repositories | `hoc clone` |
| Clone: My repositories | `hoc m` |
| Install: Releasor | `cargo install releasor` |
| Install: Claude | `curl -fsSL https://claude.ai/install.sh \| bash` |
| Update: mise | `brew upgrade mise` |
| Update: Rust | `rustup update` |
| Update: Claude | `claude update` |
| Update: Omarchy | `omarchy-update` |
| Releasor | `releasor -f <package>`, asks for the package name |
| Create rust project | `cargo new <name>`, then adds the standard project files |
| Exit | Quits the menu |

The menu only runs these commands; the tools they call (`hoc`, `brew`, `rustup`, `claude`, ...) must already be installed.
