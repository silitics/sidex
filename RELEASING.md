# Releasing Sidex

The crates, the CLI packages, and the `@sidex` libraries share one version.

## Release a Version

1. Set the version in `Cargo.toml` (`[workspace.package]`), update the exact
   versions of the workspace crates in `[workspace.dependencies]`, and set the
   version in the `package.json` files of `languages/typescript/packages/types`
   and `languages/typescript/packages/validate`. Run `cargo metadata` to update
   `Cargo.lock`, and merge the change.
2. Complete [crates.io setup](#set-up-cratesio-trusted-publishing) for any
   publishable crates that lack a trusted publisher.
3. Tag the merged commit as `vX.Y.Z` and push the tag.

The release workflow fails if a version does not match the tag. It runs all
checks, builds the distributions, and publishes:

- `@sidex/types`, `@sidex/validate`, the CLI platform packages, and `sidex-cli`
  to npm,
- the `sidex-cli` wheels to PyPI,
- the publishable Rust crates to crates.io,
- a GitHub release with the native archives.

npm, PyPI, and crates.io use trusted publishing through OIDC, so the workflow
needs no secrets. Publishing skips versions that are already on a registry, so
a failed release can be rerun. Versions like `X.Y.Z-rc.N` are published to npm's
`next` tag.

## Set Up crates.io Trusted Publishing

Create the `crates-io` environment in GitHub once. Each publishable crate must
already exist on crates.io before you can register its trusted publisher.

Publish each new crate's first version with a crates.io API token after the
checks pass on the merged release commit. For the initial workspace release,
run `python3 packaging/crates.py publish` from a clean checkout of that commit.
The command publishes all missing versions of publishable crates in dependency
order. Set `CARGO_REGISTRY_TOKEN` to a token that can create crates and update
any existing crates included in that run.

In the settings of each publishable crate on crates.io, register a trusted
publisher for the `silitics/sidex` repository, the `release.yml` workflow, and
the `crates-io` environment. Complete this setup before pushing the release tag.
See the [crates.io Trusted Publishing guide](https://crates.io/docs/trusted-publishing).
