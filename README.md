# Gavi

Gavi is the standalone home of Goya's Graphics Variation Infrastructure (GVI).
The compiler builds a Graphical Vector Inventory: a finite set of precomputed
projections for the reachable states of one parent graphic. An inventory belongs
to that parent; it is not an arbitrary image or photo codec.

**Status: source extraction, not a format release.** The Gavi name identifies
the project. The existing implementation remains `goya-gvi`, with the
`GY-GVI/0` contract, `.gvi` extension and legacy compiler identity unchanged.
There is no `GAVI/1` format or domain-neutral API in this branch.

## Start here

From the repository root, run the legacy crate's tests:

```sh
cargo test -p goya-gvi
```

- [Legacy crate](crates/goya-gvi) — compiler, inventory and graphics integration.
- [GVI contract in Goya](https://github.com/elci-group/goya/blob/014a65ebbf3a99fb438141a2ee123cb99b5b6042/docs/graphics/gvi.md) — parent binding and the original format.
- [Status icon fixture](fixtures/graphics/gvi/status_icon.gvi) — a tracked binary example.

The workspace includes `goya-gva`, `goya-graphics-ir` and
`goya-graphics-container` as temporary source dependencies. They still use Goya
graphics types, and their independent provenance has not yet been extracted.

## Provenance and compatibility

This repository retains path-filtered history from
[elci-group/goya](https://github.com/elci-group/goya). The original source
baseline was `737dbe7b4eac172a1b5a01a5a7afce1a6a646ef6`; the filtered
history HEAD at extraction was `2b9ebf8ef6f90525fc10a1fbf7521eedee288822`.

The historical Goya baseline passed 41 `goya-gvi` unit tests on 30 November 2026.
It is not a fresh result for this workspace. The tracked fixture's recorded
SHA-256 is:

```text
a58a3aa4a0920a010ec6f10dcdcd21a5a390f2921784e6be0c529487cb02d077
```

Next, document the dependency interfaces and add independent conformance and
benchmark evidence before separating the neutral core from Goya-specific
graphics behaviour. Preserve the compiler identity and binary contract during
that work.

The [workspace manifest](Cargo.toml) declares MIT or Apache 2.0.
