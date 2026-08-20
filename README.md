<p align="center">
  <img src="https://raw.githubusercontent.com/zsumz/bytecap/main/bytecap-logo.svg" alt="bytecap" width="720">
</p>

<p align="center"><strong>Byte-bounded I/O that rejects oversized inputs instead of truncating them.</strong></p>

<p align="center">
  Complete synchronous and Tokio reads with inclusive limits, one-byte EOF
  probes, and explicit failure semantics.
</p>

<p align="center">
  <a href="#install">Install</a>
  <span> · </span>
  <a href="#start">Start</a>
  <span> · </span>
  <a href="#contract">Contract</a>
  <span> · </span>
  <a href="#tokio">Tokio</a>
  <span> · </span>
  <a href="#development">Development</a>
</p>

<br />

## Install

```sh
cargo add bytecap
```

Rust 1.96 or newer is required. The default build has no runtime dependencies.

## Start

```rust
let bytes = bytecap::read_to_end(&b"hello"[..], 5)?;
let text = bytecap::read_to_string(&b"world"[..], 5)?;

let mut destination = Vec::new();
let copied = bytecap::copy(&b"bounded"[..], &mut destination, 7)?;

assert_eq!(bytes, b"hello");
assert_eq!(text, "world");
assert_eq!(copied, 7);
assert_eq!(destination, b"bounded");
# Ok::<(), bytecap::Error>(())
```

## Contract

The limit is inclusive. A successful call proves the reader reported EOF after
producing no more than the configured number of bytes.

| Input length | Limit | Result |
| ---: | ---: | --- |
| `0` | `0` | success |
| less than `N` | `N` | success |
| exactly `N` | `N` | success after an EOF probe |
| greater than `N` | `N` | `Error::LimitExceeded` |

After accepting exactly `N` bytes, bytecap performs one read into a one-byte
buffer. EOF means the input fits. A byte means the input is oversized. The
probe byte is consumed but never returned or written. Interrupted reads are
retried; another probe error is returned as `Error::Read`.

## Copy

`copy` never writes more than the configured limit and never writes the
overflow probe byte. It handles partial writes and interrupted I/O, but does
not flush or shut down the writer.

An error may leave a successfully written prefix in the destination. A writer
failure may also leave the reader ahead of that prefix by the unwritten part of
the current bounded chunk. Use a transactional destination when partial output
is unacceptable.

## Errors

Failures are reported in observation order:

1. allocation, read, and write failures;
2. EOF or overflow after the inclusive limit is filled;
3. UTF-8 validation after complete bounded input is established.

Oversized invalid UTF-8 therefore returns `Error::LimitExceeded`. Invalid
UTF-8 within the limit returns `Error::InvalidUtf8`.

## Tokio

Enable the `tokio` feature for matching asynchronous operations:

```toml
[dependencies]
bytecap = { version = "0.0.1", features = ["tokio"] }
```

```rust,ignore
let body = bytecap::tokio::read_to_end(stream, 8 * 1024 * 1024).await?;
```

The feature uses Tokio's core I/O traits and does not require a runtime handle
or the `io-util` extension traits. Dropping an in-progress future may leave a
borrowed reader advanced and a borrowed writer containing a prefix.

## Scope

bytecap provides terminal byte-bounded operations. It is not a timeout, rate
limit, compression-ratio limit, process-wide memory limit, or streaming reader
adapter. Success proves the EOF observed during the operation; a mutable source
may produce more data later.

## Development

```sh
scripts/check
```

The canonical gate runs architecture checks, formatting, Clippy, default and
all-feature tests, rustdoc, and package verification entirely offline after
dependencies are available.

Architecture changes are reviewed with:

```sh
zrail diff --base HEAD --deny-grants
```

## License

Apache-2.0. See [LICENSE](LICENSE).
