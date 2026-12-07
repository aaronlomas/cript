# Local Development

## Using a local `criptor` checkout

In production and CI, `cript` resolves `criptor` from the Git dependency declared in `src-tauri/Cargo.toml`:

```toml
criptor = { git = "https://github.com/aaronlomas/criptor.git", branch = "main" }
```

For local development, if you need to test changes against a local `criptor` checkout (for example, `../criptor` on the desktop), use a per-command Cargo config override instead of a global or committed patch.

### Example (local sibling checkout)

Run Cargo commands from the `cript` repository with:

```bash
cargo <command> --config 'patch."https://github.com/aaronlomas/criptor.git".criptor.path="/home/us-dala/Escritorio/criptor"'
```

Examples:

```bash
cargo check --config 'patch."https://github.com/aaronlomas/criptor.git".criptor.path="/home/us-dala/Escritorio/criptor"'
cargo clippy --all-targets --all-features --config 'patch."https://github.com/aaronlomas/criptor.git".criptor.path="/home/us-dala/Escritorio/criptor"' -- -D warnings
cargo test --all-features --workspace --config 'patch."https://github.com/aaronlomas/criptor.git".criptor.path="/home/us-dala/Escritorio/criptor"'
```

### Notes

- Do not add a local path patch to committed Cargo config files.
- Do not commit `Cargo.lock` changes that replace the Git `criptor` source with a local path.
- The production/CI lockfile should keep the Git source pinned for `criptor`.
