# Gavi

Gavi is the extracted home of Goya's Graphics Variation Infrastructure. This
repository currently carries the legacy `goya-gvi` implementation and retains
the `GY-GVI/0` contract, `.gvi` extension, and compiler identity for compatibility.

## Migration status

This is an auditable source extraction, not a Gavi release. The legacy crate
still uses Goya graphics types. The graphics container, graphics IR, and GVA
crates are included as source dependencies to make the workspace self-contained
while their boundaries are assessed. No GAVI/1 format or domain-neutral API is
claimed here.

The extraction retains path-filtered history from `elci-group/goya`. Its source
baseline was commit `737dbe7b4eac172a1b5a01a5a7afce1a6a646ef6` in the original
checkout; the filtered history HEAD reflects the source state at
`2b9ebf8ef6f90525fc10a1fbf7521eedee288822`.

Legacy baseline in Goya: `cargo test -p goya-gvi` passed 41 unit tests on
2026-11-30. The tracked fixture `fixtures/graphics/gvi/status_icon.gvi` has
SHA-256 `a58a3aa4a0920a010ec6f10dcdcd21a5a390f2921784e6be0c529487cb02d077`.

## Current crates

- `goya-gvi`: legacy compiler, inventory, and graphics integration.
- `goya-gva`, `goya-graphics-ir`, `goya-graphics-container`: temporary source
  dependencies copied from Goya; their independent provenance is not yet extracted.

The next migration stage is to characterize these dependency interfaces, add
independent conformance and benchmark evidence, and then separate neutral core
contracts from Goya-specific graphics behavior. Do not rename the legacy
compiler identity or modify the `.gvi` binary contract during that work.
