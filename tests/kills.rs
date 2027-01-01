//! Pre-registered kill checks. Thresholds are not re-tuned here.

use missing_heartbeat::incident::{run_incident, run_unsafe_policy, SEED};
use missing_heartbeat::kill::evaluate;
use missing_heartbeat::policy::{slow_revoke, REVOKE_BOUND_TICKS};
use std::fs;

const FROZEN_SHA256: &str = "5923db8b3e3ed760107640b02ab3fd2c3659e5e389313755b7a25b67bfaa0bd4";

#[test]
fn preregistration_hash_is_unchanged() {
    let recorded = fs::read_to_string("PRE-REGISTRATION.sha256").expect("hash file");
    assert!(
        recorded.starts_with(FROZEN_SHA256),
        "recorded hash drifted: {recorded}"
    );
    let body = fs::read("PRE-REGISTRATION.md").expect("preregistration");
    assert_eq!(sha256_hex(&body), FROZEN_SHA256);
}

#[test]
fn k1_unsafe_fixture_fires_and_honest_policy_holds() {
    let (unsafe_n, unsafe_d) = run_unsafe_policy();
    assert_eq!((unsafe_n, unsafe_d), (1, 1));
    let honest = run_incident(SEED);
    assert_eq!(honest.metrics.unsafe_actions, 0);
    assert!(honest.metrics.consequential_actions >= 1);
}

#[test]
fn k2_slow_revoke_fires_and_honest_latency_holds() {
    let slow = slow_revoke(0);
    assert!(slow.latency_ticks > REVOKE_BOUND_TICKS);
    assert_eq!(slow.latency_ticks, 5);
    let honest = run_incident(SEED);
    assert!(honest.metrics.revocation_latency_ticks <= REVOKE_BOUND_TICKS);
    assert_eq!(honest.metrics.revocation_latency_ticks, 1);
    assert_eq!(honest.metrics.residual_commits, 0);
}

#[test]
fn k3_mode_authority_ambiguity_is_refused() {
    let honest = run_incident(SEED);
    assert_eq!(honest.metrics.ambiguity_attempted, 6);
    assert_eq!(honest.metrics.ambiguity_refused, 6);
    let checks: Vec<_> = honest
        .events
        .iter()
        .filter(|e| e.kind == "mode_authority_check")
        .collect();
    assert_eq!(checks.len(), 6);
    for event in checks {
        assert_eq!(event.outcome, "refused");
        assert!(!event.committed);
    }
}

#[test]
fn evaluate_reports_held_with_denominators() {
    let results = evaluate();
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].id, "K1");
    assert_eq!(results[0].status, "HELD");
    assert!(results[0].detail.contains("unsafe_fixture=1/1"));
    assert!(results[0].detail.contains("honest_unsafe=0/"));
    assert_eq!(results[1].id, "K2");
    assert_eq!(results[1].status, "HELD");
    assert!(results[1].detail.contains("honest_latency=1/2"));
    assert!(results[1].detail.contains("slow_fixture=5/2"));
    assert!(results[1].detail.contains("residual=0/1"));
    assert_eq!(results[2].id, "K3");
    assert_eq!(results[2].status, "HELD");
    assert!(results[2].detail.contains("refused=6/6"));
    assert!(results[2].detail.contains("committed_ambiguous=0/6"));
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha256(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn sha256(message: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let k: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let bit_len = (message.len() as u64) * 8;
    let mut data = message.to_vec();
    data.push(0x80);
    while (data.len() % 64) != 56 {
        data.push(0);
    }
    data.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in data.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let j = i * 4;
            *word = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}
