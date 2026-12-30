# Friheim Market UI — agent guide

Planned Auction House window for Friheim, as a client UI plugin built on
`friheim-ui-sdk`. Friheim is a free, no-pay-to-win Ragnarok Online Renewal
server family (Pure/Swift/Storm; first server: Midgard Pure). The
1–5x / 6–20x / 50–100x figures are internal design bands: each server's
exact rate is set by Friheim and fixed for everyone — players choose a
server, never an XP rate. The Auction House **replaces alt vending**: one storefront per
account, offline sales, fixed prices and buy orders, search and price
history.

**Language rule (Allan, 2026-12-25):** Friheim product and repos are
English-first; translations are generated later from the English source.
Conversation/memory with Allan stay pt-PT; do not write new product or
repo text in Portuguese.

**Status: intent crate implemented; SDK extraction still TODO.** The
crate mirrors the shipped client window's actions as intents
(including full-screen search/categories/detail/previews) and `web/`
holds the shared website/launcher Market UI component, vendored
byte-for-byte into friheim-site and friheim-launcher. Do not invent
SDK traits locally (YAGNI) — extraction behind the `friheim-ui-sdk`
host API starts from the real SDK.

## Boundaries

Belongs here (once implementation starts): the Auction House window(s) —
search, sell, buy-order, history — as a compiled, versioned crate consumed
by the client through the SDK; its presentation state and intent emission.

Does not belong here:

- SDK traits/host API → `friheim-ui-sdk` and the host in `friheim-client`.
- **All business rules → `friheim-server`** (rAthena fork): listing
  validation, fees in zeny, duration, per-account limits, escrow, expiry,
  mail/storage delivery, anti-abuse. Reuse only the useful legacy rAthena
  Auction System base (escrow, expiry, mail delivery) on the server side.
- Packet definitions/encoding → client host + server protocol
  (PACKETVER 20250402), versioned with the SDK.
- Distribution/update → `friheim-launcher`; assets → `friheim-assets`;
  translation strings → `friheim-translation`.

Component versions are pinned by the umbrella repo `admorelli/friheim` in
`versions.lock.json`. Vending/autotrade is disabled only once this Auction
House works end to end — never before.

## Security and authority rules

- This plugin emits **intents only** (list, buy/bid, cancel, collect). It has
  no socket, no credentials, no raw game state, and it never decides whether
  an item/zeny transfer happens — the server does, and the window renders
  the server's answer, including refusals.
- Local checks (price > 0, quantity within stack) are UX only; never present
  them as enforcement, and never cache authoritative balances/listings as if
  they were truth — refresh from host-provided state.
- Assume hostile input from other accounts' listing names/prices: render as
  plain text, bound lengths, no markup interpretation.

## Layered architecture

Presentation → BLL → DML, dependencies only downward, no skipping, no cycles:

- **Presentation** — this whole repo: window layout, drawing, input,
  formatting of host-provided snapshots, intent emission. No business rules.
- **BLL** — market rules live on the server (authoritative); the client host
  may do presentation logic only. If a rule seems needed here, it is a server
  intent/validation request instead.
- **DML** — network/protocol, GRF/files, downloads: owned by the client
  host/launcher; this crate must not depend on packet, GRF or filesystem
  types, only on `friheim-ui-sdk` types.

Support code (mock host data for tests, previews) stays in dev/test modules,
separate from the shipped window and reusable by other plugin repos only via
a versioned shared crate at the second real use — never by copying.

## Code practice (when implementation starts)

- Small readable modules per window; no `unwrap()` in production paths
  unless justified; typed errors, no panics across the SDK boundary.
- Tests for presentation logic and intent construction (given snapshot X,
  action Y emits intent Z) with mock host data — no game data needed, and
  official game data is never committed anywhere.
- Depend on the pinned `friheim-ui-sdk` version; Cargo workspace inheritance
  (`workspace.dependencies`, lints, edition) where it fits;
  `cargo fmt` and `cargo clippy -- -D warnings` clean.
- Small focused commits; no secrets in git; no speculative features beyond
  the agreed Auction House scope (no vending clone, no cash-shop UI).

## Verification

Today: design changes are reviewed against `TODO.md`, the SDK TODO and the
umbrella `docs/design.md`, checking the authority boundary above explicitly.
Once code exists:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

End-to-end verification happens with the client + local server from the
umbrella repo, never against production data. Keep `TODO.md` current, record
cross-repo progress in the project `PROGRESS.md`, and on long tasks report
status roughly every 5 minutes. Do not push unless explicitly asked.

## Future work: shared AI harness (APM) — not yet

Planned, not implemented: a shared AI-agent harness for all Friheim repos
via APM (Microsoft Agent Package Manager), proposed repo
`admorelli/friheim-harness` (`.apm/{skills,instructions,agents,prompts,hooks}/`,
`apm.yml` + `apm.lock.yaml` per repo, `apm install --frozen`). Until then
this `AGENTS.md` is the source of truth; do not create that repo or install
APM unless explicitly asked. Tracked in the umbrella `TODO.md`.
