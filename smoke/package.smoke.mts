import { expect, smoke, type SmokeContext } from "smoque";

async function prepareConsumer(
  t: SmokeContext,
  directory: string,
  packagePath: string,
  name: string,
  tokio: boolean,
  source: string,
): Promise<string> {
  const features = tokio ? ', features = ["tokio"]' : "";
  const dependency =
    `bytecap = { path = ${JSON.stringify(packagePath)}, ` +
    `default-features = false${features} }`;
  const manifest = `${directory}/Cargo.toml`;

  await t.fs.mkdir(`${directory}/src`);
  await t.fs.writeText(
    manifest,
    `[workspace]

[package]
name = "${name}"
version = "0.0.0"
edition = "2024"

[dependencies]
${dependency}
`,
  );
  await t.fs.writeText(`${directory}/src/main.rs`, source);
  return manifest;
}

const syncSource = `fn main() -> Result<(), bytecap::Error> {
    let exact = bytecap::read_to_end(&b"hello"[..], 5)?;
    assert_eq!(exact, b"hello");

    let overflow = bytecap::read_to_end(&b"hello!"[..], 5)
        .expect_err("oversized input was accepted");
    assert!(overflow.is_limit_exceeded());
    assert_eq!(overflow.limit_exceeded().map(|error| error.max_bytes()), Some(5));

    let mut output = Vec::new();
    let copied = bytecap::copy(&b"world"[..], &mut output, 5)?;
    assert_eq!(copied, 5);
    assert_eq!(output, b"world");

    println!("packaged sync API passed");
    Ok(())
}
`;

const tokioSource = `use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn main() -> Result<(), bytecap::Error> {
    block_on(async {
        let exact = bytecap::tokio::read_to_end(&b"hello"[..], 5).await?;
        assert_eq!(exact, b"hello");

        let overflow = bytecap::tokio::read_to_end(&b"hello!"[..], 5)
            .await
            .expect_err("oversized async input was accepted");
        assert!(overflow.is_limit_exceeded());

        println!("packaged Tokio API passed without a runtime");
        Ok(())
    })
}
`;

smoke.suite("packaged bytecap consumer", { tags: ["package", "rust"] }, async (t) => {
  const root = t.repoRoot();
  const packagePath = t.env.path("BYTECAP_PACKAGE", { required: true }).toString();
  const work = await t.tempDir("bytecap-package-consumer");
  const target = work.path("target");
  const syncManifest = await prepareConsumer(
    t,
    work.path("sync").toString(),
    packagePath,
    "bytecap-sync-smoke",
    false,
    syncSource,
  );
  const tokioManifest = await prepareConsumer(
    t,
    work.path("tokio").toString(),
    packagePath,
    "bytecap-tokio-smoke",
    true,
    tokioSource,
  );
  const options = {
    cwd: root,
    env: { CARGO_TARGET_DIR: target.toString() },
    timeout: "5m" as const,
  };

  await t.step("default package has no runtime dependencies", async () => {
    await t.cmd("cargo", ["generate-lockfile", "--manifest-path", syncManifest, "--offline"], options);
    const tree = await t.cmd(
      "cargo",
      ["tree", "--manifest-path", syncManifest, "--locked", "--offline", "--prefix", "none"],
      options,
    );
    expect.value(tree.stdout).toContain("bytecap v0.0.1");
    expect.value(tree.stdout.includes("tokio v")).toBe(false);
  });

  await t.step("default package enforces the complete-input contract", async () => {
    const result = await t.cmd(
      "cargo",
      ["run", "--manifest-path", syncManifest, "--locked", "--offline", "--quiet"],
      options,
    );
    expect.value(result.stdout.trim()).toBe("packaged sync API passed");
  });

  await t.step("Tokio package works without a runtime handle", async () => {
    await t.cmd("cargo", ["generate-lockfile", "--manifest-path", tokioManifest, "--offline"], options);
    const result = await t.cmd(
      "cargo",
      ["run", "--manifest-path", tokioManifest, "--locked", "--offline", "--quiet"],
      options,
    );
    expect.value(result.stdout.trim()).toBe("packaged Tokio API passed without a runtime");
  });
});
