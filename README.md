# ce-market-commerce-blood (`ce_market_commerce`)

Fail-closed, C-ABI FFI-ready native Blood `v0.0.23` commerce and escrow core for `ce://market` (`caps: []` — zero host capabilities required, pure & deterministic).

## Modules

- `src/money.blood`: Checked minor-unit `Money` (`Usd`, `Kes`, `Eur`), overflow-free `checked_mul_u64`, exact quotient/remainder `platform_fee_bps` (`0..=10000` bps), and `seller_payout_minor` invariant preservation.
- `src/listing.blood`: Marketplace `Listing` / `ListingKind` types, `is_valid_ce_uri` validation, and fail-closed `validate_listing`.
- `src/escrow.blood`: Fail-closed escrow order state machine (`Pending -> Funded -> Delivered -> Released`, plus `Disputed`, `Refunded`, `Cancelled`) with mandatory owner passkey signature reference enforcement on payout release and refund.
- `src/search.blood`: Case-insensitive `search_listings` (active-only filtering + lowest-price sort) and `filter_by_currency`.
- `src/ffi.blood`: C-ABI exports (`cmc_platform_fee_bps`, `cmc_is_valid_ce_uri`) for staticlib/cdylib linking from Rust or C (`package.blood`: `ffi: Ffi { symbols: ["cmc_*"] }`).
- `src/tests.blood`: Unit tests covering money arithmetic, listing validation, escrow state transitions, search/filtering, and C-ABI FFI exports.

## Rust FFI Bindings

Drop-in Rust bindings matching `ce-net-blood-core`:
- `bindings/ce_market_commerce.rs`: Safe Rust wrappers (`platform_fee_bps`, `is_valid_ce_uri`, `MAX_FEE_BPS`, `last_trap_code`) over `libce_market_commerce.a`.
- `bindings/build_rs_snippet.rs`: Drop-in `build.rs` supporting prebuilt `CE_MARKET_COMMERCE_LIB_DIR` or on-demand `blood build ce_market_commerce --release --opt 3 --emit staticlib`.

## Verify

```sh
blood test --engine vm
blood check
blood lint
```
