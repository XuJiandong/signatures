# P-384 and P-521 verification benchmark

Run from the repository root with

```sh
cargo bench --manifest-path ecdsa/benches/verify/Cargo.toml
```

Both curves use the local ECDSA crate. The benchmark compares ordinary
verification with a prepared key on the same 128 signed messages. Each time
is the median of five runs, in microseconds per signature. Key preparation
is timed separately and excluded from the speedup. Signing and correctness
checks run outside the timed loops.

## Choosing a table size

With the `alloc` feature enabled, `vk.prepare()` uses `VerificationTableSize::Eighth`.
To choose a different size, use `prepare_with_size` and reuse the result across messages.

```rust
use ecdsa::{VerificationTableSize, signature::Verifier};

let prepared = vk.prepare_with_size(VerificationTableSize::Sixteenth);
prepared.verify(message, &signature)?;
```

The benchmark checks and times all seven sizes. These x86-64 measurements
include both the generator and public key tables. Peak heap includes
temporary buffers used during setup. The verifier itself takes 32 bytes.

| Size | P-384 retained | P-384 peak | P-521 retained | P-521 peak |
| --- | ---: | ---: | ---: | ---: |
| `Full` | 312 KiB | 372 KiB | 608 KiB | 698 KiB |
| `Half` | 156 KiB | 216 KiB | 304 KiB | 394 KiB |
| `Quarter` | 78 KiB | 108 KiB | 152 KiB | 242 KiB |
| `Eighth` (default) | 39 KiB | 54 KiB | 76 KiB | 121 KiB |
| `Sixteenth` | 19.5 KiB | 27 KiB | 38 KiB | 60.5 KiB |
| `ThirtySecond` | 9.75 KiB | 13.5 KiB | 19 KiB | 30.25 KiB |
| `SixtyFourth` | 4.875 KiB | 6.75 KiB | 9.5 KiB | 15.125 KiB |

## Example results

These measurements used one logical CPU on a Xeon E5-2670 v2 with rustc
1.95.0. Each cell is the median of three benchmark invocations. Verification
times are in microseconds per message. Setup times are in milliseconds per
key and are excluded from speedups.

| Size | P-384 setup | Verify | Speedup | P-521 setup | Verify | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ordinary | — | 1389.28 | 1× | — | 1152.23 | 1× |
| `Full` | 13.40 | 294.64 | 4.72× | 16.74 | 294.88 | 3.91× |
| `Half` | 7.65 | 314.25 | 4.42× | 9.06 | 301.65 | 3.82× |
| `Quarter` | 4.83 | 365.36 | 3.80× | 5.23 | 318.69 | 3.62× |
| `Eighth` | 3.41 | 415.07 | 3.35× | 3.46 | 356.42 | 3.23× |
| `Sixteenth` | 2.69 | 477.34 | 2.91× | 2.55 | 400.90 | 2.87× |
| `ThirtySecond` | 2.30 | 567.05 | 2.45× | 2.13 | 465.49 | 2.48× |
| `SixtyFourth` | 2.15 | 709.34 | 1.96× | 1.89 | 552.42 | 2.09× |
