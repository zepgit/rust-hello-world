# Rust Hello World

A minimal Hello World program written in Rust.

## Download

Download the latest prebuilt executable for your platform:

| Platform | Architecture | Download |
| --- | --- | --- |
| Windows | x86_64 | [ZIP](https://github.com/zepgit/rust-hello-world/releases/latest/download/rust-hello-world-windows-x86_64.zip) |
| Windows | ARM64 | [ZIP](https://github.com/zepgit/rust-hello-world/releases/latest/download/rust-hello-world-windows-aarch64.zip) |
| Linux | x86_64 | [tar.gz](https://github.com/zepgit/rust-hello-world/releases/latest/download/rust-hello-world-linux-x86_64.tar.gz) |
| Linux | ARM64 | [tar.gz](https://github.com/zepgit/rust-hello-world/releases/latest/download/rust-hello-world-linux-aarch64.tar.gz) |
| macOS | Intel | [tar.gz](https://github.com/zepgit/rust-hello-world/releases/latest/download/rust-hello-world-macos-x86_64.tar.gz) |
| macOS | Apple Silicon | [tar.gz](https://github.com/zepgit/rust-hello-world/releases/latest/download/rust-hello-world-macos-aarch64.tar.gz) |

[SHA-256 checksums](https://github.com/zepgit/rust-hello-world/releases/latest/download/SHA256SUMS)

## Run

```bash
cargo run
```

When launched interactively, the program waits for Enter so its window stays open. To exit immediately, use:

```bash
cargo run -- --no-pause
```

Expected output:

```text
Hello, world!
```

## Test

```bash
cargo test
```
