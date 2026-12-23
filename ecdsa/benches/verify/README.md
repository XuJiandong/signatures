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
