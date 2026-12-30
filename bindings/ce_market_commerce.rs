//! Drop-in safe Rust FFI bindings for `libce_market_commerce.a` (built by `blood 0.0.26`).
//!
//! ABI matches `ce_market_commerce` v0.8.0 `@export("cmc_*")` symbols built with:
//! `blood build ce_market_commerce --release --opt 3 --emit staticlib --emit-header include/ce_market_commerce.h`
//!
//! The four capability gate wrappers return status only. Only 200 means success.
//! Invalid UTF-8 returns 100 and invalid JSON returns 101. The host authenticates
//! callers and grant provenance and persists quota changes and revocations.

/// Maximum valid fee rate in basis points (100.00%).
pub const MAX_FEE_BPS: u64 = 10_000;

/// Maximum deterministic trust score (`0..=1000`).
pub const MAX_TRUST_SCORE: u32 = 1_000;

#[link(name = "ce_market_commerce", kind = "static")]
unsafe extern "C" {
    pub fn cmc_platform_fee_bps(amount_minor: u64, fee_bps: u64) -> u64;
    pub fn cmc_is_valid_ce_uri(uri_ptr: *const u8, uri_len: usize) -> u8;

    pub fn cmc_trust_score(
        completed_escrows: u32,
        verified_vouches: u32,
        high_trust_vouches: u32,
        verified_reviews_count: u32,
        avg_rating_x100: u32,
        sla_uptime_bps: u32,
        disputes_lost: u32,
        disputes_open: u32,
        account_verified: u8,
    ) -> u32;
    pub fn cmc_verify_vouch(
        voucher_ptr: *const u8,
        voucher_len: usize,
        subject_ptr: *const u8,
        subject_len: usize,
        voucher_trust_score: u32,
        weight_bps: u32,
    ) -> u8;
    pub fn cmc_referral_split_minor(gross_minor: u64, platform_bps: u64, referral_bps: u64) -> u64;
    pub fn cmc_bundle_seller_payout_minor(
        gross_minor: u64,
        platform_bps: u64,
        referral_bps: u64,
    ) -> u64;
    pub fn cmc_validate_github_handle(handle_ptr: *const u8, handle_len: usize) -> u8;
    pub fn cmc_validate_ce_git_uri(uri_ptr: *const u8, uri_len: usize) -> u8;
    pub fn cmc_contains_secret_or_loopback(text_ptr: *const u8, text_len: usize) -> u8;
    pub fn cmc_rfq_bid_admissible(
        unit_price_minor: u64,
        required_qty: u64,
        max_unit_price_minor: u64,
        budget_ceiling_minor: u64,
        seller_trust: u32,
        min_seller_trust: u32,
        auto_stage_only: u8,
        requires_external_send: u8,
    ) -> u8;
    pub fn cmc_verify_submission_json(payload_ptr: *const u8, payload_len: usize) -> u32;
    pub fn cmc_validate_public_submit_url(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn cmc_promote_staged_submission(
        state: u8,
        owner_sig_ref_ptr: *const u8,
        owner_sig_ref_len: usize,
    ) -> u8;
    pub fn cmc_submission_readiness_score(flags: u32) -> u32;
    pub fn cmc_evaluate_gated_call_json(payload_ptr: *const u8, payload_len: usize) -> u32;
    pub fn cmc_purchase_mint_grant_json(payload_ptr: *const u8, payload_len: usize) -> u32;
    pub fn cmc_meter_capability_call_json(payload_ptr: *const u8, payload_len: usize) -> u32;
    pub fn cmc_revoke_capability_grant_json(payload_ptr: *const u8, payload_len: usize) -> u32;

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

/// Computes deterministic integer trust score (`0..=1000`); returns `None` on invalid inputs.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn trust_score(
    completed_escrows: u32,
    verified_vouches: u32,
    high_trust_vouches: u32,
    verified_reviews_count: u32,
    avg_rating_x100: u32,
    sla_uptime_bps: u32,
    disputes_lost: u32,
    disputes_open: u32,
    account_verified: bool,
) -> Option<u32> {
    let score = unsafe {
        cmc_trust_score(
            completed_escrows,
            verified_vouches,
            high_trust_vouches,
            verified_reviews_count,
            avg_rating_x100,
            sla_uptime_bps,
            disputes_lost,
            disputes_open,
            if account_verified { 1 } else { 0 },
        )
    };
    if score == u32::MAX {
        None
    } else {
        Some(score)
    }
}

/// Validates a peer vouch (blocking self-vouches and out-of-range scores/weights).
#[inline]
pub fn verify_vouch(
    voucher: &str,
    subject: &str,
    voucher_trust_score: u32,
    weight_bps: u32,
) -> bool {
    let (vp, vl) = slice_ptr(voucher.as_bytes());
    let (sp, sl) = slice_ptr(subject.as_bytes());
    unsafe { cmc_verify_vouch(vp, vl, sp, sl, voucher_trust_score, weight_bps) != 0 }
}

/// Computes exact affiliate/referral minor units when `platform_bps + referral_bps <= MAX_FEE_BPS`.
#[inline]
pub fn referral_split_minor(
    gross_minor: u64,
    platform_bps: u64,
    referral_bps: u64,
) -> Option<u64> {
    let out = unsafe { cmc_referral_split_minor(gross_minor, platform_bps, referral_bps) };
    if out == u64::MAX { None } else { Some(out) }
}

/// Computes exact seller payout minor units after platform + referral splits.
#[inline]
pub fn bundle_seller_payout_minor(
    gross_minor: u64,
    platform_bps: u64,
    referral_bps: u64,
) -> Option<u64> {
    let out = unsafe { cmc_bundle_seller_payout_minor(gross_minor, platform_bps, referral_bps) };
    if out == u64::MAX { None } else { Some(out) }
}

/// Returns `true` iff `handle` is a strictly valid GitHub handle.
#[inline]
pub fn validate_github_handle(handle: &str) -> bool {
    let (ptr, len) = slice_ptr(handle.as_bytes());
    unsafe { cmc_validate_github_handle(ptr, len) != 0 }
}

/// Returns `true` iff `uri` is a strictly valid `ce://git/...` URI.
#[inline]
pub fn validate_ce_git_uri(uri: &str) -> bool {
    let (ptr, len) = slice_ptr(uri.as_bytes());
    unsafe { cmc_validate_ce_git_uri(ptr, len) != 0 }
}

/// Returns `true` if `text` contains a leaked secret or internal loopback URL.
#[inline]
pub fn contains_secret_or_loopback(text: &str) -> bool {
    let (ptr, len) = slice_ptr(text.as_bytes());
    unsafe { cmc_contains_secret_or_loopback(ptr, len) != 0 }
}

/// Returns `true` iff an agent RFQ bid satisfies all budget, trust, and passkey-staging invariants.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn rfq_bid_admissible(
    unit_price_minor: u64,
    required_qty: u64,
    max_unit_price_minor: u64,
    budget_ceiling_minor: u64,
    seller_trust: u32,
    min_seller_trust: u32,
    auto_stage_only: bool,
    requires_external_send: bool,
) -> bool {
    unsafe {
        cmc_rfq_bid_admissible(
            unit_price_minor,
            required_qty,
            max_unit_price_minor,
            budget_ceiling_minor,
            seller_trust,
            min_seller_trust,
            if auto_stage_only { 1 } else { 0 },
            if requires_external_send { 1 } else { 0 },
        ) != 0
    }
}

/// Verifies a JSON-encoded `SubmissionDraft` (`0` = valid `VerifiedStaged`, nonzero = fail-closed code).
#[inline]
pub fn verify_submission_json(payload: &str) -> u32 {
    let (ptr, len) = slice_ptr(payload.as_bytes());
    unsafe { cmc_verify_submission_json(ptr, len) }
}

/// Returns `true` iff `url` is a canonical public `https://` non-IP non-RFC2606 URL or valid `ce://` URI.
#[inline]
pub fn validate_public_submit_url(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { cmc_validate_public_submit_url(ptr, len) != 0 }
}

/// Returns `true` iff `state == 1` (`VerifiedStaged`) and `owner_sig_ref` is a valid `CatalogPublish` passkey ref.
#[inline]
pub fn promote_staged_submission(state: u8, owner_sig_ref: &str) -> bool {
    let (ptr, len) = slice_ptr(owner_sig_ref.as_bytes());
    unsafe { cmc_promote_staged_submission(state, ptr, len) != 0 }
}

/// Computes deterministic integer `0..=100` submission readiness score; returns `None` on unknown flag bits.
#[inline]
pub fn submission_readiness_score(flags: u32) -> Option<u32> {
    let score = unsafe { cmc_submission_readiness_score(flags) };
    if score == u32::MAX { None } else { Some(score) }
}

/// Evaluate an `FfiEvaluateGatedCallPayload` and return its gate status.
#[inline]
pub fn evaluate_gated_call_json(payload: &str) -> u32 {
    let (ptr, len) = slice_ptr(payload.as_bytes());
    unsafe { cmc_evaluate_gated_call_json(ptr, len) }
}

/// Check a `PurchaseCapabilityRequest` including the Pay reference when required.
#[inline]
pub fn purchase_mint_grant_json(payload: &str) -> u32 {
    let (ptr, len) = slice_ptr(payload.as_bytes());
    unsafe { cmc_purchase_mint_grant_json(ptr, len) }
}

/// Check a `MeterCallRequest` against the supplied quota and revocations.
#[inline]
pub fn meter_capability_call_json(payload: &str) -> u32 {
    let (ptr, len) = slice_ptr(payload.as_bytes());
    unsafe { cmc_meter_capability_call_json(ptr, len) }
}

/// Check whether a `RevokeGrantRequest` produces a valid tombstone.
#[inline]
pub fn revoke_capability_grant_json(payload: &str) -> u32 {
    let (ptr, len) = slice_ptr(payload.as_bytes());
    unsafe { cmc_revoke_capability_grant_json(ptr, len) }
}

/// Return the last Blood runtime trap code on the current thread (`0` = no trap).
#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
