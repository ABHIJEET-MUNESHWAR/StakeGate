//! Integration tests for stakegate-types invariants.

use chrono::Utc;
use stakegate_types::{Bps, Chain, Delegation, DelegatorId, Validator};

#[test]
fn validator_rejects_bad_commission() {
    assert!(Validator::new("eth-1", Chain::Ethereum, 10_001, Utc::now()).is_err());
    assert!(Validator::new("eth-1", Chain::Ethereum, 500, Utc::now()).is_ok());
    assert!(Validator::new("", Chain::Solana, 500, Utc::now()).is_err());
}

#[test]
fn delegator_validation() {
    assert!(DelegatorId::new("").is_err());
    assert!(DelegatorId::new("alice").is_ok());
    assert!(DelegatorId::new("x".repeat(65)).is_err());
}

#[test]
fn chain_codes() {
    assert_eq!(Chain::Ethereum.base_unit(), "gwei");
    assert_eq!(Chain::Solana.base_unit(), "lamports");
}

#[test]
fn bps_clamps_and_applies() {
    assert_eq!(Bps::new(20_000).value(), 10_000);
    assert_eq!(Bps::new(2_500).apply(400), 100);
}

#[test]
fn delegation_zero_rejected() {
    let v = Validator::new("v", Chain::Solana, 0, Utc::now()).unwrap();
    let d = DelegatorId::new("bob").unwrap();
    assert!(Delegation::new(v.id, d, 0, Utc::now()).is_err());
}
