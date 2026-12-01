# Migration record

Directive: `ELCI-GAVI-MIG-001`  
Status: extraction workspace; not a release candidate.

## Provenance

The GVI implementation was extracted from `elci-group/goya` with path-filtered
Git history. The current extraction HEAD is
`2b9ebf8ef6f90525fc10a1fbf7521eedee288822`; the original checkout's `HEAD` at
the time of extraction was `737dbe7b4eac172a1b5a01a5a7afce1a6a646ef6`.
Filtered history contains four commits changing `crates/goya-gvi`.

Three source dependencies were copied from the Goya checkout to permit an
independent workspace build. They are snapshots, not history-preserving
extractions:

| Crate | Source commit | Coupling observed |
| --- | --- | --- |
| `goya-graphics-container` | `601b640703a2e89b3f31bb47c9fd16db61a68556` | GVI container header, section, limits, encoding and parsing APIs |
| `goya-graphics-ir` | `484ed1da27e422f5da5967e85b1549aa47af6060` | Paths, styles, affine transforms, diagnostics, and reference renderer used by tests |
| `goya-gva` | `484ed1da27e422f5da5967e85b1549aa47af6060` | GVA source encoding and path/style geometry record encoding |

## Baseline evidence

- Source command: `cargo test -p goya-gvi` in Goya, 2026-11-30.
- Extracted command: `cargo test -p goya-gvi` here, 2026-11-30.
- Both runs passed 41 unit tests and 0 doc tests.
- Legacy fixture: `fixtures/graphics/gvi/status_icon.gvi`.
- Fixture SHA-256: `a58a3aa4a0920a010ec6f10dcdcd21a5a390f2921784e6be0c529487cb02d077`.
- Legacy format and cache identity remain declared as `GY-GVI/0` and
  `goya-gvi 0.0.1 (GY-GVI/0)` in the extracted implementation.

These results establish test parity for the current source snapshot only. They
do not establish byte-equivalent output across independent builds, cross-branch
consumer coverage, binary compatibility for all historical fixtures, or
performance parity.

## Interface assessment

The GVI crate directly uses all three dependency crates. `goya-graphics-ir`
types appear throughout state and resolution operations; `goya-gva` supplies
canonical graphic and style encodings; the container crate supplies the
GY-GVI/0 envelope. The GVI test module also uses the graphics IR reference
renderer as its dynamic-resolution oracle. Therefore, these crates cannot be
replaced by shallow type aliases without preserving graphics semantics and
binary encodings. Their copied sources remain explicitly temporary pending
separate extraction or a well-tested adapter boundary.

## Local branch consumer survey

The following local branches contain the `goya-gvi` crate and/or direct
references to it. This is a preliminary survey of refs present in the Goya
checkout on 2026-11-30, not proof that these are all active project branches.
Remote-only branches and external consumer repositories were not available to
this scan.

| Local branch | Direct consumer/configuration evidence |
| --- | --- |
| `Casa` | `crates/goya-casa/Cargo.toml` |
| `Diablos` | package only |
| `Lantern` | `crates/goya-scene-graphics/Cargo.toml` |
| `arachnid/bloom-link` | `crates/arachnid/Cargo.toml`, `crates/emperor-runtime/Cargo.toml`, `crates/goya-scene-graphics/Cargo.toml` |
| `arachnid/v0.2` | `crates/arachnid/Cargo.toml`, `crates/emperor-runtime/Cargo.toml`, `crates/goya-scene-graphics/Cargo.toml` |
| `arachnid/v0.3` | `crates/arachnid/Cargo.toml`, `crates/emperor-runtime/Cargo.toml`, `crates/goya-scene-graphics/Cargo.toml` |
| `aragon/bloom-link` | `crates/arachnid/Cargo.toml`, `crates/emperor-runtime/Cargo.toml`, `crates/goya-scene-graphics/Cargo.toml` |
| `aragon/live-on-lantern` | `crates/goya-scene-graphics/Cargo.toml` |
| `consolidate` | `goya-casa`, `goya-diablos`, `goya-diablo-free-runtime`, `goya-scene-graphics`, `goya-scene-runtime`, `arachnid`, `emperor-runtime`, and Cortados evidence manifest |
| `diablos/phase0` | `goya-casa`, `goya-diablos`, `goya-diablo-free-runtime`, and Cortados evidence manifest |
| `nebula/v0.1` | package only |
| `viuda/v0.1` | `arachnid`, `emperor-runtime`, `goya-scene-graphics`, `goya-scene-runtime` |

The scan found no occurrence on the other local branch refs. Since branches
are not all necessarily active and names do not reliably identify maintained
lines, owners must confirm active branches before Goya cutover.

## Remaining acceptance work

1. Establish canonical source branch/commit and enumerate consumers on all
   active branches, then freeze the complete baseline.
2. Preserve source history for dependency code or establish its canonical
   ownership; avoid duplicate implementations of GY-GFXC/GY-GVA encodings.
3. Separate neutral state-model contracts from graphics effects and types.
4. Add differential checks for binary output, resolution, diagnostics,
   certificates, parent bindings, and invalid inputs across the full fixture set.
5. Capture paired benchmarks and memory measurements on controlled hardware.
6. Build the compatibility facade and change Goya consumers only after the
   above equivalence evidence passes.
7. Establish independent CI, governance, security reporting, and release
   authority before publishing Gavi.
