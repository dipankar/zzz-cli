# Privacy & Consent

zzz is designed for privacy-friendly, cookie-less analytics, following a similar approach to tools such as Plausible and Fathom. Whether a deployment needs a consent banner depends on your jurisdiction and on how you configure and use it; this page describes what the software does, not legal advice.

## Consent-Exempt Mode (default)

The default `exempt` mode is intended for deployments that rely on the audience-measurement consent exemption available in some jurisdictions. It is built so that:

- **No cookies** -- sessionStorage only (cleared on tab close)
- **Daily-rotating IP salt** -- same IP produces different hashes each day, preventing cross-day tracking
- **No cross-site tracking** -- no fingerprinting
- **Self-hosted** -- data never leaves your infrastructure
- **No raw IPs** -- IPs are hashed (SHA-256), never stored raw

Check the guidance of your data-protection authority (for example the French CNIL's audience-measurement exemption conditions) before relying on this mode. Note that the request log also stores the user agent, referrer and query string, and form submissions store whatever fields the form sends.

## Daily-Rotating IP Salt

```
IP: 203.0.113.42
Day 1 hash: sha256("203.0.113.42:2026-04-05") → a3f2b8c9...
Day 2 hash: sha256("203.0.113.42:2026-04-06") → 7e1d4a2f...
```

Same IP, different hash each day. Unique visitor counting works within a day but not across days.

Configure in `zzz.toml`:

```toml
[consent]
mode = "exempt"
daily_salt = true    # set to false for persistent hashing
```

## Consent Modes

| Mode | Banner | Tracking | IP Hashing | Use Case |
|------|--------|----------|-----------|----------|
| `exempt` (default) | None | Immediate | Daily-rotating salt | Consent-exempt audience measurement |
| `strict` | Opt-in banner | After consent | Standard SHA-256 | Explicit consent required |
| `notice` | Opt-out banner | Immediate | Daily-rotating salt | Transparency without blocking |

Set via `data-consent-mode` attribute on the script tag:

```html
<script src="/analytics.js"
        data-consent-mode="exempt"
        async defer></script>
```

Or server-side via `zzz.toml`:

```toml
[consent]
mode = "strict"
```

## Consent Banner

In `strict` and `notice` modes, analytics.js shows a minimal bottom bar:

- Accept / Deny buttons
- "Do Not Sell My Personal Information" link (CCPA)
- Consent stored in `localStorage` (not a cookie)
- Customizable text via `data-banner-text`, `data-accept-text`, `data-deny-text`

Public API:

```javascript
window.zzzRevokeConsent()  // withdraw consent
window.zzzGetConsent()     // returns "exempt", "granted", "denied", or "pending"
```

## GeoIP

zzz supports MaxMind GeoLite2 for IP-to-location lookup.

**Fallback chain**: MaxMind .mmdb → CDN headers (Cloudflare CF-IPCountry, Vercel X-Vercel-IP-Country) → None

Configure in `zzz.toml`:

```toml
[geoip]
mmdb_path = "/path/to/GeoLite2-City.mmdb"
```

GeoIP lookup happens *before* IP hashing, so the raw IP is never stored. Both country and city are captured when the .mmdb is configured.

## Data Erasure (Right to Erasure)

GDPR Article 17 -- delete all data for a specific visitor:

```bash
# Erase by IP hash
zzz data erase --ip-hash abc123... --confirm

# Erase by session ID
zzz data erase --session-id uuid-here --confirm
```

Deletes matching rows from `request_logs`, `engagement_events`, and `form_submissions`. Requires `--confirm` flag as safety gate.

API endpoint:

```
POST /api/v1/data/erase
Authorization: Bearer your-key
{ "ip_hash": "abc123..." }
→ { "status": "erased", "rows_deleted": 42 }
```
