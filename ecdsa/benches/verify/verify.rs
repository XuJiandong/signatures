use ecdsa::VerificationTableSize;
use ecdsa::signature::{Signer, Verifier};
use std::{hint::black_box, time::Instant};
macro_rules! bench {
    ($p:ident) => {{
        use $p::ecdsa::{Signature, SigningKey};
        let sk = SigningKey::from_slice(&[37; 32]).unwrap_or_else(|_| {
            let mut b = $p::FieldBytes::default();
            b[2] = 37;
            SigningKey::from_slice(&b).unwrap()
        });
        let vk = sk.verifying_key();
        let sigs: Vec<Signature> = (0..128u8).map(|i| sk.sign(&[i])).collect();
        let measure = |verifier: &dyn Verifier<Signature>| {
            let mut samples = [0.0; 5];
            for sample in &mut samples {
                let start = Instant::now();
                for (i, sig) in sigs.iter().enumerate() {
                    black_box(verifier)
                        .verify(&[i as u8], black_box(sig))
                        .unwrap();
                }
                *sample = start.elapsed().as_secs_f64() * 1e6 / sigs.len() as f64;
            }
            samples.sort_by(f64::total_cmp);
            samples[2]
        };
        let baseline = measure(vk);
        println!("{} baseline {baseline:.2} µs", stringify!($p));
        use VerificationTableSize::*;
        vk.prepare().verify(&[0], &sigs[0]).unwrap();
        for size in [
            Full,
            Half,
            Quarter,
            Eighth,
            Sixteenth,
            ThirtySecond,
            SixtyFourth,
        ] {
            let start = Instant::now();
            let key = vk.prepare_with_size(size);
            let setup = start.elapsed();
            for (i, s) in sigs.iter().enumerate() {
                assert!(key.verify(&[i as u8 + 1], s).is_err());
            }
            use ecdsa::signature::hazmat::{PrehashSigner, PrehashVerifier};
            for n in [32, 48, 64, 66, 80] {
                let mut h = vec![255; n];
                let s: Signature = sk.sign_prehash(&h).unwrap();
                key.verify_prehash(&h, &s).unwrap();
                h[0] = 0;
                assert!(key.verify_prehash(&h, &s).is_err());
            }
            let prepared = measure(&key);
            println!(
                "  {size:?}  setup {setup:.2?}  prepared {prepared:.2} µs  speedup {:.2}×",
                baseline / prepared
            );
        }
    }};
}
fn main() {
    bench!(p384);
    bench!(p521);
}
