# rust-log-parser

A dependency-free log viewer that labels lines containing ERROR, WARN, or INFO and prints a summary.

```sh
cargo run -- application.log
cargo test
```

Matching is case-insensitive. Lines without a recognized level are labeled OTHER. The original log is never modified.

## License

MIT.
