<p align="center">
  <img src="https://raw.githubusercontent.com/zsumz/bytecap/main/bytecap-logo.svg" alt="bytecap" width="720">
</p>

<p align="center"><strong>Byte-bounded I/O that rejects oversized inputs instead of truncating them.</strong></p>

bytecap reads or copies a stream only when the complete input fits. If another
byte exists after the limit, it returns an error. Oversized input never becomes
a successful truncated value.

Rust 1.96 or newer is required. The default build has no runtime dependencies.

## Install

```sh
cargo add bytecap
```

## Start

```rust
let body = bytecap::read_to_end(&b"hello"[..], 5)?;
assert_eq!(body, b"hello");

let mut output = Vec::new();
bytecap::copy(&b"world"[..], &mut output, 5)?;
assert_eq!(output, b"world");
# Ok::<(), bytecap::Error>(())
```

## Contract

The limit is inclusive. A successful call proves the reader reported EOF after
producing no more than the configured number of bytes.

| Input length | Limit | Result |
| ---: | ---: | --- |
| `0` | `0` | success |
| less than `N` | `N` | success |
| exactly `N` | `N` | success after an EOF check |
| greater than `N` | `N` | `Error::LimitExceeded` |

After accepting exactly `N` bytes, bytecap performs one read into a one-byte
buffer. EOF means the input fits. A byte means it is too large. The probe byte
is consumed but never returned or written.

### Copy

`copy` handles partial writes and interrupted I/O. It does not flush or shut
down the writer. An error may leave a written prefix behind, so use a temporary
destination when output must be all-or-nothing.

### Errors

Errors keep their observation order: allocation, read, and write failures are
returned when encountered; the EOF probe then decides fit or overflow; UTF-8
validation runs last. Oversized invalid UTF-8 therefore reports
`Error::LimitExceeded`.

## Tokio

Enable the `tokio` feature for the same contract over asynchronous I/O:

```toml
[dependencies]
bytecap = { version = "0.0.1", features = ["tokio"] }
```

```rust,ignore
let body = bytecap::tokio::read_to_end(stream, 8 * 1024 * 1024).await?;
```

The feature uses Tokio's core I/O traits and does not require a runtime handle
or `io-util`. Cancelling an operation may leave a reader advanced or a writer
containing a prefix.

bytecap is not a timeout, rate limit, compression-ratio limit, process-wide
memory limit, or streaming reader adapter.

## Development

```sh
scripts/check
zrail diff --base HEAD --deny-grants
```

The canonical gate checks architecture, formatting, Clippy, tests, rustdoc, and
the packaged crate.

## License

Apache-2.0. See [LICENSE](LICENSE).
