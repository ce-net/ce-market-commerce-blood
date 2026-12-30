# ce-market-commerce-blood (`ce_market_commerce`)

Fail-closed, zero-I/O (`caps: []`), C-ABI FFI-ready Pure Blood `0.0.26` universal social-commerce, Airbnb-for-Compute real-money B2B escrow, Web-of-Trust, supply-chain, software bundle tracker, and compute auto-earning core (`v0.6.0`) for `ce://market`.

## Architecture Overview

`ce_market_commerce` implements deterministic, zero-float marketplace accounting and all 14 universal social-commerce protocol primitives for both humans and autonomous AI agents with zero host I/O:

- **Integer Minor-Unit Money (`money`)**: Overflow-checked `u64` arithmetic for `USD`, `KES`, and `EUR` with exact `platform_fee_bps` (`0..=10000`) and `seller_payout_minor` invariants.
- **Listings & Search (`listing`, `search`)**: Strict `ce://` URI validation for `Capability`, `Service`, `Compute`, and `Hardware` listings plus case-insensitive search and currency filtering.
- **Fail-Closed Escrow (`escrow`)**: Enforces `Created -> Funded -> Delivered -> Released` (plus `Disputed`, `Refunded`, `Cancelled`), blocks case/whitespace self-buys, and requires an owner passkey signature reference (`owner_sig_ref`) for every payout release or refund.
- **Airbnb-for-Compute Real-Money B2B Escrow (`real_money_escrow`)**: Checked `i64` minor-unit math across `USD` (cents), `EUR` (cents), `SEK` (öre), and `KES` (cents); exact 10,000-bps multi-vendor B2B revenue splits with deterministic primary remainder; metered WASM compute proof binding (`wasm_job_cid`, `wasm_output_blake3`, `fuel_used`, `wall_ms`); strict `passkey:Pay:*` hardware passkey lock (`PasskeyRequiredPay { approve_uri: "ce://approve" }`); replay/double-spend rejection; Byzantine 2-of-3 dispute refund + host slash receipts; and deterministic BLAKE3 `RealMoneySettlementReceipt` + selective-disclosure `ce://accounting` ledger entries across `StripeUsd`, `StripeEur`, `SwishSek`, `MpesaKes`, and `SepaInvoice`.
- **Compute Auto-Earning (`compute_earn`)**: Matches idle CPU/GPU `ComputeOffer`s against `ComputeRequest`s with load caps (`MAX_COMPUTE_LOAD_PCT = 85%`), self-match prevention, and ceiling-rounded hourly quoting.
- **Universal Sellable Verticals (`verticals`)**: 12 universal verticals (`Software`, `Game`, `AISystem`, `Compute`, `Service`, `Factory`, `Logistics`, `Hardware`, `Data`, `Governance`, `PhysicalGood`, `Bundle`), fulfillment modes (`InstantCapability`, `MeteredCompute`, `MilestoneFactory`, `TrackedShipment`, `Subscription`), `ListingKind` bridging, and integer SLA validation.
- **Verified Human & AI Agent Accounts (`accounts`)**: `AccountKind` (`Human`, `AutonomousBot`, `Organization`, `Factory`, `LogisticsProvider`, `ComputeProvider`), non-zero 64-hex Ed25519 pubkey checks, signed GitHub handle/repo & `ce://git` bindings, `CE-SCOPE-20` visibility scopes, spoofed-handle blocking, and checked social follow/unfollow counters.
- **Web-of-Trust & Peer Attestation (`trust`)**: Deterministic integer `0..=1000` trust score combining completed escrows, independent peer vouches, verified buyer reviews, SLA uptime bps, and dispute penalties — with case/whitespace-normalized self-vouch, self-review, and duplicate defenses.
- **Social Threads, RFQs, Bounties & Bids (`threads`)**: Thread posts (`Discussion`, `VerifiedReview`, `ReleaseNote`, `RFQ`, `Bid`, `Bounty`), upvote/repost counters, moderation tombstones, competitive RFQ bid selection, and fail-closed secret/loopback scrubbing (`http://127.0.0.1`, `localhost`, `sk-`, `ghp_`, `AKIA`, PEM private keys).
- **Supply Chain, Bundles, Arbitration & Agent Negotiation (`supply_chain`)**:
  - 6-stage fulfillment & logistics milestone tracker (`Quoted -> EscrowFunded -> Manufacturing -> QualityVerified -> InTransit -> Delivered`) with customs/DDP proof hashes.
  - Multi-item stack bundle quotes with exact `platform + referral + seller == gross` conservation.
  - 3-of-5 independent community dispute arbitration quorum blocking self-arbitration and enforcing `owner_sig_ref` passkey lock.
  - Agent RFQ auto-negotiation envelope strictly enforcing `auto_stage_only == true` and preserving all 4 personal-signature passkey locks (`Pay`, `SignLegal`, `PermanentDelete`, `ExternalSend`).

## Quickstart

```sh
blood test --engine vm
```

Run the full verification suite:

```sh
blood check && blood test --engine vm && blood lint
```

## Modules

| Module | Key Types & Functions | Responsibility |
| --- | --- | --- |
| `src/lib.blood` | `PROTOCOL_VERSION`, `SocialCommerceProtocol`, `social_commerce_protocol` | v0.6.0 protocol version & 14-feature manifest |
| `src/money.blood` | `Currency`, `Money`, `checked_add_u64`, `checked_sub_u64`, `checked_mul_u64`, `platform_fee_bps`, `seller_payout_minor` | Checked minor-unit `USD`/`KES`/`EUR` math & exact basis-point fee split |
| `src/listing.blood` | `ListingKind`, `ListingVisibility`, `BundleTier`, `Listing`, `is_valid_ce_uri`, `validate_listing` | Marketplace listing invariants, B2B bundle tiers & hardened `ce://` URI validation |
| `src/escrow.blood` | `EscrowOrder`, `OrderState`, `create_order`, `fund_order`, `mark_delivered`, `release_payout`, `refund_order`, `cancel_order` | Fail-closed escrow state machine with owner-signature payout lock & self-buy defense |
| `src/real_money_escrow.blood` | `RealMoneyCurrency`, `PaymentRail`, `RevenueSplitSpec`, `MeteredComputeEscrow`, `RealMoneySettlementReceipt`, `DisputeRefundAndSlashReceipt`, `RealMoneyEscrowLedger` | Airbnb-for-Compute metered escrow, checked `i64` USD/EUR/SEK/KES splits, Byzantine 2-of-3 dispute slash/refund & BLAKE3 + `ce://accounting` receipts |
| `src/bundle_tracker.blood` | `SoftwareBundle`, `InstalledSoftwareRecord`, `validate_bundle`, `record_install` | Cross-device software bundle manifests, visibility/org access control & install tracker |
| `src/search.blood` | `search_listings`, `filter_by_currency` | Case-insensitive active listing search (sorted by lowest price) & currency filter |
| `src/compute_earn.blood` | `ComputeOffer`, `ComputeRequest`, `ComputeMatch`, `quote_compute_minor`, `match_compute_offer` | 1-command compute & skill auto-earning matcher with load cap & self-match guard |
| `src/verticals.blood` | `MarketVertical`, `FulfillmentMode`, `SlaMetadata`, `VerticalListing`, `validate_vertical_listing` | 12 universal sellable verticals, fulfillment compatibility & integer SLA contract validation |
| `src/accounts.blood` | `AccountKind`, `CeScope`, `GitHubBinding`, `CeGitBinding`, `MarketAccount`, `validate_account`, `follow_account` | Verified human/AI accounts, Ed25519 keys, GitHub & `ce://git` bindings, spoof & self-follow guards |
| `src/trust.blood` | `Vouch`, `ReviewAttestation`, `TrustProfileInput`, `validate_vouch`, `validate_review_attestation`, `compute_trust_score` | Web-of-Trust deterministic `0..=1000` integer scoring & self/duplicate attestation defenses |
| `src/threads.blood` | `PostKind`, `ThreadPost`, `contains_secret_or_loopback`, `validate_thread_post`, `tombstone_post`, `select_best_rfq_bid` | Social threads, verified reviews, RFQs/bounties/bids, tombstones & secret/loopback scrubbing |
| `src/supply_chain.blood` | `ShipmentTracker`, `BundleItem`, `ReferralSplit`, `DisputeCase`, `AgentNegotiationEnvelope`, `evaluate_agent_rfq_bid` | 6-stage logistics milestones, stack bundles, referral splits, 3-of-5 arbitration & passkey-safe agent RFQ staging |
| `src/ffi.blood` | 10 `cmc_*` C-ABI exports | Fail-closed C-ABI `@export` surface (`ffi: Ffi { symbols: ["cmc_*"] }`) |
| `src/tests.blood`, `src/social_commerce_tests.blood` & `src/real_money_escrow_tests.blood` | Full VM unit & adversarial test suites | Complete regression & adversarial coverage across all v0.1.0–v0.6.0 modules, FFI exports, and real-money escrow invariants |

## C-ABI FFI Exports (`cmc_*`)

| Symbol | Purpose | Fail-Closed Behavior |
| --- | --- | --- |
| `cmc_platform_fee_bps` | Checked bps platform fee in minor units | Returns `u64::MAX` on `fee_bps > 10000` |
| `cmc_is_valid_ce_uri` | Strict `ce://` URI validation | Returns `0` on invalid UTF-8 or non-`ce://` |
| `cmc_trust_score` | Deterministic `0..=1000` integer trust score | Returns `u32::MAX` on out-of-range inputs |
| `cmc_verify_vouch` | Peer vouch & self-vouch check | Returns `0` on self-vouch, invalid UTF-8, or bad bounds |
| `cmc_referral_split_minor` | Affiliate/referral minor-unit split | Returns `u64::MAX` if `platform_bps + referral_bps > 10000` |
| `cmc_bundle_seller_payout_minor` | Exact seller payout after platform + referral split | Returns `u64::MAX` on invalid bps |
| `cmc_validate_github_handle` | Strict GitHub username validation | Returns `0` on invalid UTF-8 or malformed handle |
| `cmc_validate_ce_git_uri` | Strict `ce://git/...` URI validation | Returns `0` on invalid UTF-8 or non-`ce://git/` URI |
| `cmc_contains_secret_or_loopback` | Secret token & loopback URL scanner | Returns `1` (flagged) on invalid UTF-8 or detected leak |
| `cmc_rfq_bid_admissible` | Agent RFQ budget/trust/passkey-staging admission | Returns `0` if `auto_stage_only == 0`, `requires_external_send == 1`, or caps exceeded |

### Build Static Library & C Header

```sh
blood build ce_market_commerce --release --opt 3 \
  --emit staticlib --emit-header include/ce_market_commerce.h \
  -o dist/libce_market_commerce.a
```

### Rust Integration

Drop-in Rust bindings live in `bindings/`:

- **`bindings/ce_market_commerce.rs`**: Safe Rust wrappers for all 10 `cmc_*` exports over `libce_market_commerce.a`.
- **`bindings/build_rs_snippet.rs`**: Drop-in `build.rs` supporting prebuilt `CE_MARKET_COMMERCE_LIB_DIR` or on-demand `blood build ce_market_commerce --release --opt 3 --emit staticlib`.

### Blood Package Integration

Pure Blood cells can depend on `ce_market_commerce` directly as a `Dep` in `package.blood` without any C-ABI shim.

## Contributing & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for Blood `0.0.26` setup, PR checks, and publishing to the CE-Net Capability Graph via `ce-market-cli contribute`.
- See [CHANGELOG.md](CHANGELOG.md) for release and security hardening history.
- Licensed under the [MIT License](LICENSE).
