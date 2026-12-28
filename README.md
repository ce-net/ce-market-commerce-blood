# ce-market-commerce-blood (`ce_market_commerce`)

Fail-closed, C-ABI FFI-ready Blood `v0.0.23` commerce, escrow, and compute auto-earning core for `ce://market` (`caps: []`).

## Architecture Overview

`ce_market_commerce` implements deterministic marketplace accounting, fail-closed escrow state transitions, listing search, and idle-compute auto-earning without floating-point arithmetic or host I/O:

- **Integer Minor-Unit Money (`money`)**: Overflow-checked `u64` arithmetic for `USD`, `KES`, and `EUR` with exact `platform_fee_bps` (`0..=10000`) and `seller_payout_minor` invariants.
- **Listings & Search (`listing`, `search`)**: Strict `ce://` URI validation for `Capability`, `Service`, `Compute`, and `Hardware` listings plus case-insensitive search and currency filtering.
- **Fail-Closed Escrow (`escrow`)**: Enforces `Pending -> Funded -> Delivered -> Released` (plus `Disputed`, `Refunded`, `Cancelled`), blocks self-buys (including case/whitespace obfuscation), and requires an owner passkey signature reference (`owner_sig_ref`) for every payout release or refund.
- **Compute Auto-Earning (`compute_earn`)**: Matches idle CPU/GPU `ComputeOffer`s against `ComputeRequest`s with load caps (`MAX_COMPUTE_LOAD_PCT = 85%`), self-match prevention, and deterministic hourly quoting.

## Quickstart

```sh
blood test --engine vm
```

Run the full local verification suite:

```sh
blood test --engine vm && blood check && blood lint
```

## Modules

| Module | Key Types & Functions | Responsibility |
| --- | --- | --- |
| `src/money.blood` | `Currency`, `Money`, `checked_mul_u64`, `platform_fee_bps`, `seller_payout_minor` | Checked minor-unit `USD`/`KES`/`EUR` math & exact basis-point fee split |
| `src/listing.blood` | `ListingKind`, `Listing`, `is_valid_ce_uri`, `validate_listing` | Marketplace listing invariants & hardened `ce://` URI validation |
| `src/escrow.blood` | `EscrowOrder`, `EscrowState`, `create_order`, `fund_order`, `mark_delivered`, `release_order`, `refund_order`, `cancel_order` | Fail-closed escrow state machine with owner-signature payout lock & self-buy defense |
| `src/search.blood` | `search_listings`, `filter_by_currency` | Case-insensitive active listing search (sorted by lowest price) & currency filter |
| `src/compute_earn.blood` | `ComputeOffer`, `ComputeRequest`, `ComputeMatch`, `quote_compute_minor`, `match_compute_offer` | 1-command compute & skill auto-earning matcher with load cap & self-match guard |
| `src/ffi.blood` | `cmc_platform_fee_bps`, `cmc_is_valid_ce_uri` | C-ABI `@export` surface (`ffi: Ffi { symbols: ["cmc_*"] }`) |
| `src/tests.blood` | 17 VM unit & adversarial tests | Full coverage of money math, escrow transitions, self-trade defense, search, compute matching & FFI |

## FFI & Integration Guide

### Build Static Library & C Header

```sh
blood build ce_market_commerce --release --opt 3 \
  --emit staticlib --emit-header include/ce_market_commerce.h \
  -o dist/libce_market_commerce.a
```

### Rust Integration

Drop-in Rust bindings live in `bindings/`:

- **`bindings/ce_market_commerce.rs`**: Safe Rust wrappers (`platform_fee_bps`, `is_valid_ce_uri`, `MAX_FEE_BPS`, `last_trap_code`) over `libce_market_commerce.a`.
- **`bindings/build_rs_snippet.rs`**: Drop-in `build.rs` supporting prebuilt `CE_MARKET_COMMERCE_LIB_DIR` or on-demand `blood build ce_market_commerce --release --opt 3 --emit staticlib`.

### Blood Package Integration

Pure Blood cells can depend on `ce_market_commerce` directly as a `Dep` in `package.blood` without any C-ABI shim.

## Contributing & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for Blood `0.0.23` setup, PR checks, and publishing to the CE-Net Capability Graph via `ce-market-cli contribute`.
- See [CHANGELOG.md](CHANGELOG.md) for release and security hardening history.
- Licensed under the [MIT License](LICENSE).
