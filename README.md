# Kaggi

Search exported ChatGPT conversations from the terminal.

Kaggi imports a ChatGPT data export into a local Tantivy index, then lets you search by keyword or browse results in a terminal interface.

## Install

Requires Rust and Cargo.

```sh
cargo install --path .
```

## Use

Download your ChatGPT data export and import the ZIP archive:

```sh
kaggi import chatgpt-export.zip
kaggi search "your query"
kaggi tui
```

To keep the index somewhere other than `/tmp/loreterm/index`, pass `--index`:

```sh
kaggi import chatgpt-export.zip --index ./kaggi-index
kaggi search "your query" --index ./kaggi-index
kaggi tui "your query" --index ./kaggi-index
```

## TUI controls

| Key | Action |
| --- | --- |
| `/` | Focus search |
| `Tab` | Move between panels |
| `↑` / `↓` | Move through results or preview |
| `n` / `p` | Next or previous match |
| `m` | Toggle full message or snippet |
| `o` / `Enter` | Open the selected conversation |
| `y` | Copy the selected message |
| `Y` | Copy the conversation link |
| `Esc` | Quit |
