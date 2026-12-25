# Instructions for AI agents: obfuscating a Rust project

For coding agents asked to obfuscate someone's Rust code with this project. It is not a guide to contributing to this repo.

Behavior described here was checked against `rust-obfuscator` 1.1.1 and `cryptify` 3.2.2.

## Pick an approach

| Goal | Use |
| --- | --- |
| Protect specific strings or functions | The [`cryptify`](https://crates.io/crates/cryptify) macros, added by hand |
| Obfuscate many files at once | The `rust-obfuscator` CLI, which inserts `cryptify` macros for you |

Tell the user before you start: this raises the effort of reverse engineering, but it is not a security boundary. Strings are XORed with a key and decrypted at runtime, and the default key is public. Do not use it to protect API keys, passwords, or other secrets shipped in a binary.

## Option 1: macros

```sh
cargo add cryptify
```

```rust
fn main() {
    cryptify::flow_stmt!(); // inserts a dummy loop
    let msg = cryptify::encrypt_string!("hello"); // String, not &str
    println!("{}", msg);
    println!("{}", cryptify::encrypt_string!("inline"));
}
```

- `encrypt_string!` takes one string literal and returns a `String`. Borrow it (`&msg`) where a `&str` is needed.
- It cannot be used in a `const` or `static` initializer, in a pattern, or as a format string.
- Use `cryptify` 3.2.2 or later for text with characters above U+00FF, such as `→`, `日本` or emoji. Earlier versions silently corrupt them. In an existing project, run `cargo update -p cryptify` and check the version with `cargo tree`.
- Keep the dependency name `cryptify`. The macros expand to `cryptify::...` paths.

## Option 2: CLI

The CLI is not on crates.io. Install it from git:

```sh
cargo install --git https://github.com/dronavallipranav/rust-obfuscator rust-obfuscator
```

The CLI never edits its input. It writes to `obfuscated_code/` in the current directory, using only the file name. It does not enter subdirectories, so files with the same name from different directories (such as `mod.rs`) overwrite each other. Process one directory at a time.

Work on a copy and keep the original as the source of truth, because the output loses regular comments and formatting. From the root of the user's crate:

```sh
rsync -a --exclude target --exclude .git ./ ../my-crate-obfuscated/
cd ../my-crate-obfuscated
cargo add cryptify

find src -type d | while read -r dir; do
  rm -rf obfuscated_code
  rust-obfuscator "$dir"
  if [ -d obfuscated_code ]; then cp obfuscated_code/*.rs "$dir"/; fi
done
rm -rf obfuscated_code

cargo fmt
cargo test
cargo build --release
```

In a workspace, copy the whole workspace, then run `cargo add` and the loop inside each member crate.

### Flags

| Flag | Effect |
| --- | --- |
| `--no_string` | Skip string encryption |
| `--no_flow` | Skip control-flow obfuscation |
| `--disable_macro` | Write dummy loops into the source instead of calling `flow_stmt!`. String encryption still needs `cryptify` |
| `--var` | Rename variables and private functions. Incomplete, and often needs compiler errors fixed by hand. Leave it off unless the user asks |
| `-p <0-100>` | Upper bound on the percentage of strings to encrypt (default 100) |

### What the CLI misses

- It only encrypts literals assigned directly in a `let`, such as `let s = "text";`. Literals in `const`, `static`, function arguments, and macros such as `println!` stay in plaintext.
- It can also skip an eligible `let`. Its limit is the number of string literals in the file, but every initialized `let` counts toward it, so later strings in a file with many `let`s may be left alone.
- It does not add a dummy loop to every function.

Wrap anything important that it missed with `cryptify::encrypt_string!` by hand.

### Common compiler errors

- `expected &str, found String`: borrow the value, or change `let s: &str = cryptify::encrypt_string!("x");` to `let s = ...;` and pass `&s`.
- `cannot find cryptify` (or an unresolved crate): add the dependency to that crate's `Cargo.toml`.

## `CRYPTIFY_KEY`

Leave this unset unless the user wants a custom key. It is read when the macro expands **and again when the program runs**. If the two differ, strings decrypt to garbage with no error, so everyone running the binary needs the same variable set.

Cargo does not rebuild when the key changes. Run `cargo clean` before building with a new one.

## Before you report success

1. Build and run the project's tests on the obfuscated copy.
2. Run the program and check that its text output is correct.
3. Search the release binary for each string the user cares about. No match is the result you want:

   ```sh
   grep -a -c "the original string" target/release/<binary>
   ```

4. Tell the user which strings are still in plaintext and what you changed by hand.
