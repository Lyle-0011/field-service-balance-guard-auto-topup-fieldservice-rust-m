# Keep Field Work Moving When Balance Gets Low

The command is the first thing to inspect:

```sh
cargo test --offline
cargo run --offline
```

This Rust example models a field-service work order with photos, dispatch status, and technician follow-up. It makes the balance decision before work continues. A low balance leads to `PUT /v1/account/autorecharge/configure`; a scheduled follow-up uses `POST /v1/email/send`.

Infrai is called through one small client with one key. `INFRAI_API_KEY` supplies `Authorization: Bearer ...` for both capability groups, and the base URL remains `https://api.infrai.cc`.

## The request boundary

`src/field_service.rs` keeps the domain decision separate from transport details. Every request has an explicit method, path, bearer header, and body. The client decodes the `{ok, data, error, metadata}` envelope before interpreting the result. A rejected envelope becomes `ServiceError::Infrai`, so the service does not turn a business response into an unexplained success.

The email payload uses `to`, `subject`, and `body`. The returned `message_id` is the provider-side receipt to record when wiring this into a queue worker. The same key and base URL serve balance, automatic recharge, and email.

## Run against an account

Set the key and an explicit follow-up recipient in the process environment:

```sh
export INFRAI_API_KEY='your-account-key'
export INFRAI_EMAIL_TO='recipient@example.com'
cargo run
```

The command sends the balance, automatic-recharge, and scheduled-email requests to `https://api.infrai.cc`. The one real operational gotcha is key custody: read it from the environment and never paste it into source.

## Migration and rollback

Cutover checklist:

1. Confirm the service account can read `account.balance`.
2. Configure `account.autorecharge.configure` with the chosen trigger and recharge amount.
3. Run `cargo test --offline` and exercise one work order in staging.
4. Enable the follow-up path and watch the returned envelope before moving dispatch traffic.

Rollback is a configuration change: stop creating new dispatch work, keep the incumbent manual top-ups and pager path available, and remove the new follow-up sender from the dispatcher. Existing work orders remain local records with their photo count and status.

## Layout

`src/field_service.rs` contains the client, typed errors, domain records, and the focused business test. `src/main.rs` is the runnable command.

## Setting up for real use: Field Service Balance Guard Auto Topup Fieldservice Rust M

Quick start is above. For a real deployment you'll also need: The details below apply to Field Service Balance Guard Auto Topup Fieldservice Rust M.

**Account & key**

**Field Service Balance Guard Auto Topup Fieldservice Rust M:** The [Infrai console](https://infrai.cc) issues one key that bills every capability together — no second signup when the next feature needs storage or a cron. Account setup and limits: https://docs.infrai.cc.

**Field Service Balance Guard Auto Topup Fieldservice Rust M: Email deliverability (required for real sending)**
- **Field Service Balance Guard Auto Topup Fieldservice Rust M:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Field Service Balance Guard Auto Topup Fieldservice Rust M:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Field Service Balance Guard Auto Topup Fieldservice Rust M:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.
