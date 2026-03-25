# env-switch

`env-switch` is a small CLI for choosing an environment template file and copying it to `.env`.

It scans the current directory for files that match the pattern `.env.template.*`, presents them as a numbered list, and copies the selected file to `.env`.

## Example

Given these files:

```text
.env.template.dev
.env.template.prod
.env.local
```

Running:

```bash
cargo run
```

will show:

```text
Available environment files:
1. .env.template.dev
2. .env.template.prod
Select a file by number (1-2):
```

Choosing `1` copies `.env.template.dev` to `.env`.

## Rules

- Only files matching `.env.template.*` are listed.
- Files such as `.env`, `.env.local`, and `.env.template` are ignored.
- Directories are ignored.

## Development

Run the test suite with:

```bash
cargo test
```
