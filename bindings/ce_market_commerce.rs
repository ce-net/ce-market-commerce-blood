//! Drop-in safe Rust FFI bindings for `libce_market_commerce.a` (built by `blood 0.0.23`).
//!
//! ABI matches `ce_market_commerce` `@export("cmc_*")` symbols built with:
//! `blood build ce_market_commerce --release --opt 3 --emit staticlib --emit-header include/ce_market_commerce.h`

/// Maximum valid fee rate in basis points (100.00%).
pub const MAX_FEE_BPS: u64 = 10_000;

#[link(name = "ce_market_commerce", kind = "static")]
unsafe extern "C" {
    pub fn cmc_platform_fee_bps(amount_minor: u64, fee_bps: u64) -> u64;
    pub fn cmc_is_valid_ce_uri(uri_ptr: *const u8, uri_len: usize) -> u8;

    pub fn blood_last_trap_code() -> i32;
}

#[inline]
fn slice_ptr(s: &[u8]) -> (*const u8, usize) {
    if s.is_empty() {
        (core::ptr::null(), 0)
    } else {
        (s.as_ptr(), s.len())
    }
}

/// Computes the checked integer platform fee in minor units for `amount_minor` at `fee_bps` (`0..=10000`).
/// Returns `None` if `fee_bps > MAX_FEE_BPS` (fail-closed).
#[inline]
pub fn platform_fee_bps(amount_minor: u64, fee_bps: u64) -> Option<u64> {
    if fee_bps > MAX_FEE_BPS {
        return None;
    }
    Some(unsafe { cmc_platform_fee_bps(amount_minor, fee_bps) })
}

/// Returns `true` iff `uri` is a valid non-empty `ce://` capability URI with no whitespace.
#[inline]
pub fn is_valid_ce_uri(uri: &str) -> bool {
    let (ptr, len) = slice_ptr(uri.as_bytes());
    unsafe { cmc_is_valid_ce_uri(ptr, len) != 0 }
}

/// Return the last Blood runtime trap code on the current thread (`0` = no trap).
#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
