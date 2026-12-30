# Changelog

All notable changes to `ce-market-commerce-blood` (`ce_market_commerce`) are documented in this file.

## [0.7.1] - 2026-12-30

### Added — Pure Blood `0.0.26` `/submit/` Read-Only Auto-Verifier & Passkey-Gated Staging Queue (Spec v1.1)
- **`src/submit_verifier.blood`**:
  - Implemented deterministic, zero-float, zero-host-IO (`caps: []`) `/submit/` verification (`verify_submission`), isolated staging (`stage_submission`), redacted status projection (`sanitize_queue_status`), envelope integrity check (`verify_staged_envelope`), decoupled catalog promotion (`promote_staged_submission`), separate welcome-email authorization (`authorize_submit_welcome_email`), and deterministic rejection tombstones (`deny_staged_submission`).
  - **All 4 `foreman-business-live` Spec v1.1 fixes**:
    1. **RFC 2606 Hard Rejection**: Hard-rejects `example.com`, `example.net`, `example.org`, `*.example`, `*.test`, `*.invalid`, `*.localhost` (`SubmitError.ReservedRfc2606Domain`).
    2. **`SpeakerProvenance` Classification**: Deterministic `VerifiedDomainMatch`, `RoleInboxSameDomain`, `FreeMailUnverified` (e.g. `Switchfrog`), and `CompanyOnlyUnknown` (e.g. `CIDE`/`Pangolinfo`) classification with operator review warnings surfaced on `ce://approve`.
    3. **`/deals/` Founder-Perk Metadata & Free-Tool Support**: Validates `perk_expiry_utc` (strict UTC `YYYY-MM-DD` / RFC3339 parser rejecting malformed & expired perks fail-closed), records `card_required: Option<bool>`, and explicitly permits `price_minor == 0` for free tools (`Useful Goods Co`) and RFQ-only factories (`INTEC Busan`).
    4. **Decoupled `CatalogPublish` vs. `ExternalSend` (Global Email Stop `A7`-Safe)**: `promote_staged_submission` unlocks live catalog publishing with hardware `passkey:CatalogPublish:<16+>` (plus `passkey:Pay:<16+>` when paid escrow is enabled) while emitting `emails_sent == 0` even when stop `A7` is active; `authorize_submit_welcome_email` is a separate gate that hard-blocks under `A7` (`GlobalEmailStopA7Active`), enforces `passkey:ExternalSend:<16+>`, and requires `ce-humanize >= 90%`.
  - **10-Family Secret/PII & Loopback/SSRF/Local-Path Scanner**: Fail-closed across all text fields for OpenAI/Stripe/GitHub/AWS/GCP/Slack/PEM/JWT/DB-URI/SSN leaks plus `127.0.0.1`, `localhost`, `169.254.*`, RFC1918 private IPs, `[::1]`, `file://`, `/Users/`, `/home/`.
  - **CE-SCOPE-20 Isolation, Schema/Fulfillment Bounds & Collision Guard**: Enforces `EmptyOrgId` / `ScopeEscalation`, blocks spoofed system handles (`admin`, `ceo`, `system`, `ce-net`), rejects `<script>` XSS and incompatible vertical/fulfillment combinations, normalizes URLs (stripping `www.`, `:443`, fragments, UTM params) to block duplicate URL/slug/CID collisions, and isolates `LowSignal` directory-blast spam (`submi.io`, score `< 40`, `notify_operator = false`).
  - **Deterministic BLAKE3 Receipts & `ApprovalQueueEnvelope`**: Content-addressed `blake3:<64-hex>` CIDs and `sub_<12-hex>` receipt IDs; never auto-approves untrusted submissions (`auto_approved == false`, `external_send_triggered == false`, `approve_uri == "ce://approve"`).
- **`src/ffi.blood` & `bindings/ce_market_commerce.rs`**:
  - Added 4 Spec §3.3 fail-closed C-ABI exports (`cmc_verify_submission_json`, `cmc_validate_public_submit_url`, `cmc_promote_staged_submission`, `cmc_submission_readiness_score`) and matching safe Rust wrappers.
- **`src/submit_verifier_tests.blood`**:
  - Added 6 comprehensive unit & adversarial VM test suites (48/48 total VM tests passing with 0 `blood lint` findings; 42 prior + 6 new) covering all 9 real inbound lead archetypes, 10-family secret/PII & loopback/local-path rejections, RFC 2606 denials, CE-SCOPE-20/spoofing/expiry checks, URL/slug/CID collision & `LowSignal` isolation, decoupled `CatalogPublish` under `A7` vs `ExternalSend` locks, and FFI parity.
- **`package.blood` & `src/lib.blood`**: Bumped canonical version to `0.7.1`.

### Rollback Target
- Previous verified tag/commit: `v0.7.0` (`f5ff865`)
- Exact rollback command: `git checkout v0.7.0` (verified 42/42 VM tests passing on `foreman-ops-1`)

## [0.7.0] - 2026-12-30

### Fixed & Added — Cross-Cell `@pub16` DID-Suffixed `ce://` URIs & `/api/compute/offers` Alias (Blood `0.0.26`)
- **`src/listing.blood`**:
  - Upgraded `is_valid_ce_uri` (and C-ABI `cmc_is_valid_ce_uri`) to accept permissionless `@<pub16>`..`@<pub64>` DID-suffixed `ce://` capability URIs (`ce://<slug>@<16..64-lower-hex>[/<path>]`, matching `ce-group-apply` / `cell:ce.groups@1.0.0`) via new `is_valid_did_pub_suffix`.
  - Preserved strict fail-closed rejection of userinfo spoofing (`ce://evil@good/op`, `ce://user@host`), all-zero/uppercase/malformed publisher keys, multiple `@`, `@` in path segments, non-`ce://` schemes (`http://`, `https://`), loopback hosts (`127.*`, `localhost`, `0.0.0.0`, `2130706433`), path traversal (`..`), and embedded secrets (`sk-`, `ghp_`, `AKIA`, PEM keys).
- **`src/search.blood`**:
  - Added `is_compute_offers_alias_path`, `normalize_catalog_query_path` (mapping `/api/compute/offers[?<params>]` -> `/api/catalog?kind=Compute[&<params>]`), and `compute_offers_catalog` projecting active `ListingKind.Compute` listings deterministically by price + ID.
- **`src/tests.blood`**:
  - Added comprehensive VM unit & adversarial tests covering `@pub16` acceptance, fail-closed spoofing/loopback/secret/traversal denials, FFI parity, and `/api/compute/offers` alias resolution.
- **`package.blood` & `src/lib.blood`**: Bumped canonical version to `0.7.0` (rollback target: `v0.6.0` / `05308f8`).

## [0.6.0] - 2026-12-30

### Added — Airbnb-for-Compute Real-Money Escrow & Multi-Company B2B Settlement Engine (Blood `0.0.26`)
- **`src/real_money_escrow.blood`**:
  - **Checked `i64` Minor-Unit Arithmetic**: Zero-float overflow-checked `checked_add_i64`, `checked_sub_i64`, `checked_mul_i64`, `checked_add_real_money`, `checked_sub_real_money`, `checked_mul_real_money`, and ceiling-rounded `quote_metered_compute` across **`USD` (cents), `EUR` (cents), `SEK` (öre), and `KES` (cents)** rejecting negative/zero-price exploits, overflow, and currency mismatches fail-closed.
  - **Multi-Vendor B2B Revenue Splits**: `compute_b2b_revenue_splits` enforcing `sum(bps) == 10000`, unique valid `did:ce:...` recipients, strictly one primary vendor, and deterministic integer remainder assignment to the primary vendor so `sum(payouts) == gross_minor` holds mathematically for every positive `i64`.
  - **Metered Compute Proof Binding & 5 Payment Rails**: Links `escrow_id`, `buyer_did`, `buyer_legal_cid`, `seller_did`, `host_did`, `wasm_job_cid`, `wasm_output_blake3`, `fuel_used`, `wall_ms`, `currency`, `gross_minor`, `payment_rail` (`StripeUsd`, `StripeEur`, `SwishSek`, `MpesaKes`, `SepaInvoice`), and `owner_sig_ref` with strict currency-to-rail matching and self-trade/secret/loopback rejection.
  - **Fail-Closed Security Invariants**:
    1. Hardware `Pay` passkey lock (`validate_pay_passkey_sig` requiring `passkey:Pay:*`, blocking empty and bot/agent-spoofed refs with `PasskeyRequiredPay { approve_uri: "ce://approve" }`).
    2. Verified `wasm_output_blake3` delivery proof check (`DeliveryProofMismatch` on empty, all-zero, malformed, or mismatched digest).
    3. Single-settlement & duplicate-escrow replay protection (`DoubleSpendRejected`).
    4. Byzantine 2-of-3 compute dispute adjudication (`resolve_byzantine_compute_dispute`) issuing deterministic buyer refund + cheating-host slash receipt (`DisputeRefundAndSlashReceipt`), while protecting honest hosts (`NoByzantineMismatch`) and blocking host self-verification.
    5. Deterministic BLAKE3 `RealMoneySettlementReceipt` + independent verifier (`verify_settlement_receipt_digest`) + selective-disclosure `ce://accounting` (`AccountingLedgerEntry`, Swedish BAS accounts `1930`/`3011`/`2420`, zero raw PII/IBANs).
- **`src/real_money_escrow_tests.blood`**: Added 7 comprehensive Pure Blood `0.0.26` VM unit & adversarial tests proving every arithmetic, split-conservation, passkey-lock, delivery-proof, double-spend, rail-mismatch, Byzantine-slash, tamper-detection, and multi-company 5-rail B2B federation invariant.
- **`package.blood` & `src/lib.blood`**: Bumped canonical version to `0.6.0` (preserving published `v0.5.0` intact).

## [0.5.0] - 2026-12-30

### Unified Canonical Trunk (Blood `0.0.26`)
Reconciled the diverged 3-commit production server branch (`97ed4ba`, `5de5ac0`, `8f14085`) with the `v0.4.0` 14-feature social-commerce & C-ABI FFI core (`50c91ba`) into one canonical Pure Blood `0.0.26` trunk:
- **`src/money.blood` (P09-01)**: Added checked `checked_add_u64`, `checked_sub_u64`, `checked_add_money`, `checked_sub_money`, `checked_mul_money` and fail-closed `MoneyError.Underflow` / `MoneyError.CurrencyMismatch`.
- **`src/listing.blood` (P09-17)**: Added `BundleTier`, `bundle_unit_price_minor`, `bundle_total_money`, universal `ListingKind` (`Software`, `Bundle`, `Data`, `AiSystem`), `ListingVisibility` (`PublicOpenSource`, `PublicCommercial`, `OrgInternal`, `DevicePrivate`), and `ScopedListing`.
- **`src/bundle_tracker.blood`**: Added `SoftwareBundle`, `InstalledSoftwareRecord`, `InstallStatus`, `TrackerError`, strict slug/SHA-256/launch-unit validation, visibility/org access control, and cross-device install tracking.
- **`src/search.blood`**: Added `filter_by_kind` preserving input order.
- **`src/verticals.blood` & `src/supply_chain.blood`**: Bridged all 8 `ListingKind` variants to `MarketVertical` and handled all `MoneyError` variants fail-closed across escrow, FFI, and supply-chain modules.
- **Preserved 100% of `v0.4.0`**: All 14 social-commerce features, all 10 `cmc_*` C-ABI FFI exports, and all combined VM unit/adversarial tests.

## [0.4.0] - 2026-12-30

### Added — Universal Social-Commerce Core (14-Feature Protocol, Blood `0.0.26`)
- **`src/lib.blood`**: Protocol version (`0.4.0`) and `SocialCommerceProtocol` 14-feature manifest.
- **`src/verticals.blood`**: 12 universal sellable verticals (`Software`, `Game`, `AISystem`, `Compute`, `Service`, `Factory`, `Logistics`, `Hardware`, `Data`, `Governance`, `PhysicalGood`, `Bundle`), `FulfillmentMode` compatibility rules, legacy `ListingKind` bridge, and fail-closed integer `SlaMetadata` validation.
- **`src/accounts.blood`**: Unified verified human & AI agent accounts (`Human`, `AutonomousBot`, `Organization`, `Factory`, `LogisticsProvider`, `ComputeProvider`), non-zero 64-hex Ed25519 pubkey checks, GitHub handle/repo & `ce://git` bindings, `CE-SCOPE-20` visibility scopes, spoofed system-handle rejection, and checked follow/unfollow transitions blocking self-follow.
- **`src/trust.blood`**: Web-of-Trust & peer attestation engine (`Vouch`, `ReviewAttestation`, `TrustProfileInput`) computing deterministic zero-float `0..=1000` trust scores with case/whitespace-normalized self-vouch, self-review, and duplicate-attestation defenses.
- **`src/threads.blood`**: Social threads (`Discussion`, `VerifiedReview`, `ReleaseNote`, `RFQ`, `Bid`, `Bounty`), upvote/repost counters, moderation tombstones, competitive RFQ bid selector, and fail-closed secret/loopback leak scanner (`http://127.0.0.1`, `localhost`, `sk-`, `ghp_`, `AKIA`, PEM private keys).
- **`src/supply_chain.blood`**:
  - 6-stage fulfillment & logistics milestone tracker (`Quoted -> EscrowFunded -> Manufacturing -> QualityVerified -> InTransit -> Delivered`) with customs/DDP and delivery receipt hashes.
  - Multi-item stack bundle quotes and affiliate/referral fee splits preserving `platform + referral + seller == gross` with zero overflow.
  - 3-of-5 independent community dispute arbitration quorum blocking self-arbitration and enforcing `owner_sig_ref` passkey locks.
  - Agent RFQ auto-negotiation envelope strictly enforcing `auto_stage_only == true` and preserving all 4 passkey locks (`Pay`, `SignLegal`, `PermanentDelete`, `ExternalSend`).
- **`src/ffi.blood` & `bindings/ce_market_commerce.rs`**: Added 8 new fail-closed C-ABI exports (`cmc_trust_score`, `cmc_verify_vouch`, `cmc_referral_split_minor`, `cmc_bundle_seller_payout_minor`, `cmc_validate_github_handle`, `cmc_validate_ce_git_uri`, `cmc_contains_secret_or_loopback`, `cmc_rfq_bid_admissible`) alongside preserved v0.2.0 exports (`cmc_platform_fee_bps`, `cmc_is_valid_ce_uri`).
- **`src/social_commerce_tests.blood`**: Added 10 comprehensive unit and adversarial test suites (27/27 total VM tests passing with 0 `blood lint` findings).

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
