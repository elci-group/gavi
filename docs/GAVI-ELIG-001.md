# GAVI-ELIG-001 — Operative eligibility record

**Status:** Admitted for implementation. This directive does not admit a GPU backend, a new `.gvi` section, or a GAVI/1 format.
**Repository:** `/home/sal/gavi`
**Depends on:** `GY-GVI/0` operative spans in `crates/goya-gvi/src/operative.rs` and `docs/graphics/gvi-operative.md`.

## 1. Why this increment

VCPOGI can name a geometric responsibility only when its inputs, outputs, arithmetic, and memory bound are explicit. Gavi already evaluates operative spans in closed form. It does not publish which of those spans are eligible to be named.

This increment adds that record. Runtime presentation stays validation, index lookup, and presentation. No transform moves onto a device.

## 2. Classification

| Op | Code | Class | Reason |
| --- | --- | --- | --- |
| `LITERAL` | 0 | Ineligible | The values are stored. There is no closed-form responsibility to delegate. |
| `CONST` | 1 | Eligible | `c`, checked `i64`. |
| `LINE` | 2 | Eligible | `a + k·d`, checked `i128` intermediate, result fits `i64`. |
| `RATIO` | 3 | Eligible | `a + floor(k·N / D)` with `D ≥ 1`, floor via `div_euclid`. |
| `NUMBERED` | 4 | Conditional | Decimal labels use the canonical `i64` form. The arithmetic is exact. The output is text, so a numeric scheduler must not treat it as an `i64` result. |
| any other code | — | Ineligible | Unknown op. |

Eligible and conditional spans charge a fixed memory bound: the span parameters only, independent of the run length. `LITERAL` charges the stored payload and is never eligible. Overflow remains an error. There is no wrapping and no saturation.

## 3. Required implementation

Add `crates/goya-gvi/src/eligibility.rs` and declare it from `lib.rs`.

Expose:

- an enum with variants `Eligible`, `Conditional`, and `Ineligible`;
- a record carrying the op code, the class, a stable name (`LITERAL`, `CONST`, `LINE`, `RATIO`, `NUMBERED`, or `UNKNOWN`), and whether the memory charge is fixed;
- `classify(op: u8) -> Responsibility`.

Do not change operative encoding, decoding, or the `.gvi` container. Do not add a GPU, wgpu, or `unsafe` block. The workspace already forbids `unsafe` where the crate does. Keep that.

## 4. Tests

In the new module:

- codes 0, 1, 2, 3, and 4 classify as the table above;
- code 5 and code 255 are `Ineligible` and named `UNKNOWN`;
- eligible and conditional records report a fixed memory charge;
- `LITERAL` does not;
- existing `goya-gvi` tests still pass, which locks the byte format.

## 5. Rejection

A change to operative bytes, a device allocator, or a claim that this record speeds Gavi up is outside this directive. No performance number is claimed.
