# Changelog

All notable changes to `ce-market-commerce-blood` (`ce_market_commerce`) are documented in this file.

## [0.3.0] - 2026-12-28

### Security Hardening (`81b9c28`)
- **`listing.blood`**: Hardened `ce://` URI validation to reject malformed schemes, traversal, and invalid characters.
- **`escrow.blood`**: Blocked case- and whitespace-obfuscated self-buy attempts and rejected control characters in signature/payment references.
- **`compute_earn.blood`**: Hardened compute self-match checks against case/whitespace normalization bypasses.
- Added adversarial regression tests in `src/tests.blood` (17/17 VM tests passing).

### Added (`db69e2f`)
- **`compute_earn.blood`**: 1-command compute & skill auto-earning matcher (`ComputeOffer`, `ComputeRequest`, `ComputeMatch`, `quote_compute_minor`, `match_compute_offer`, `MAX_COMPUTE_LOAD_PCT`).

## [0.2.0] - 2026-12-28

### Added (`43cc74d`, `113cff7`)
- **`ffi.blood` & `bindings/`**: C-ABI exports (`cmc_platform_fee_bps`, `cmc_is_valid_ce_uri`), drop-in Rust bindings, and `build.rs` snippet.
- **`search.blood`**: Case-insensitive `search_listings` (active-only filtering + lowest-price sort) and `filter_by_currency`.

## [0.1.0] - 2026-12-28

### Added (`2c433f1`)
- Initial fail-closed Blood `v0.0.23` (`caps: []`) commerce and escrow core:
  - `money.blood`: Checked integer minor-unit `Money` (`Usd`, `Kes`, `Eur`), `checked_mul_u64`, `platform_fee_bps`, `seller_payout_minor`.
  - `listing.blood`: Marketplace `Listing`, `ListingKind`, and `validate_listing`.
  - `escrow.blood`: Fail-closed `EscrowOrder` state machine with mandatory owner passkey signature reference on release and refund.
