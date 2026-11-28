# Funnel Management

Agents can create, manage, and run named conversion funnels with sequential analysis.

## Commands

### Create a funnel

```bash
zzz funnel create checkout --steps /cart,/checkout,/payment,/thank-you
```

Saved in `~/.zzz/config.toml` under the site:

```toml
[sites.mysite.funnels.checkout]
name = "checkout"
steps = ["/cart", "/checkout", "/payment", "/thank-you"]
```

### List funnels

```bash
zzz funnel list
```

### Run a funnel

```bash
zzz funnel run checkout --range 30d --format json
```

### Delete a funnel

```bash
zzz funnel delete checkout
```

## Sequential Analysis

Funnels use **sequential session-based analysis**. A session counts for step N only if the user visited step N *after* visiting step N-1 within the same session. This is stricter than simple per-page counting.

## Output

```json
{
  "command": "funnel.run",
  "data": [
    {"step": "/cart", "step_number": 1, "sessions": 1200, "conversion_pct": 100.0, "drop_off_pct": 0.0},
    {"step": "/checkout", "step_number": 2, "sessions": 800, "conversion_pct": 66.7, "drop_off_pct": 33.3},
    {"step": "/payment", "step_number": 3, "sessions": 500, "conversion_pct": 62.5, "drop_off_pct": 37.5},
    {"step": "/thank-you", "step_number": 4, "sessions": 420, "conversion_pct": 84.0, "drop_off_pct": 16.0}
  ],
  "meta": { "total_rows": 4 }
}
```

- `conversion_pct`: conversion rate from the *previous* step
- `drop_off_pct`: drop-off rate from the previous step
- Total funnel conversion: step_4.sessions / step_1.sessions = 35%

## Ad-Hoc Funnels

You can also run funnels without saving them:

```bash
zzz analytics funnel --steps /,/pricing,/signup --range 7d
```
