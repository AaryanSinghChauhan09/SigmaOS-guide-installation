# SigmaOS-guide-installation

Installation partition-planning validator: models partition recipes
(mount point, filesystem, size), validates install layouts (EFI
presence, root filesystem, swap policy, mount ordering, size sanity),
and emits an install-order plan — inspired by calamares partitioning
and Debian partman.

> **Consolidation:** this repo is consolidated into
> [SigmaOS-api-documentation](https://github.com/AaryanSinghChauhan09/SigmaOS-api-documentation)
> (working implementation) and archived; kept for reference.
> See `COMPONENT.toml` `[consolidation]`.

- **Category:** Documentation / installer tooling
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## See Also

- [COMPONENT.toml](COMPONENT.toml) — component contract
- [STATUS.md](STATUS.md) — working status and agent rules
