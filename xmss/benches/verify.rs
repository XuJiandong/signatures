//! End-to-end detached verification with a fixed XMSS key and signature.

use std::{hint::black_box, time::Instant};
use xmss::{KeyPair, XmssSha2_10_256};

fn main() {
    const ITERATIONS: u32 = 1_000;
    let message = b"XMSS verification benchmark";
    let mut keypair = KeyPair::<XmssSha2_10_256>::from_seed(&[42; 96]).expect("valid seed");
    let signature = keypair.signing_key().sign_detached(message).expect("sign");
    let key = keypair.verifying_key();
    let verify = || {
        black_box(key)
            .verify_detached(black_box(&signature), black_box(message))
            .expect("valid signature");
    };

    for _ in 0..100 {
        verify();
    }
    let mut samples = [0; 9];
    for ns in &mut samples {
        let start = Instant::now();
        for _ in 0..ITERATIONS {
            verify();
        }
        *ns = start.elapsed().as_nanos() / u128::from(ITERATIONS);
    }
    samples.sort_unstable();
    println!(
        "XmssSha2_10_256 verify_detached: {} ns/op (median)",
        samples[samples.len() / 2]
    );
}
