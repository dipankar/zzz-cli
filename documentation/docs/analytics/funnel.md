# Funnel Analysis

Funnel analysis tracks how many unique visitors pass through a sequence of pages.

## Usage

```bash
zzz analytics funnel --steps /,/pricing,/signup,/thank-you [--range 30d]
```

Steps are comma-separated page paths representing the funnel stages.

## Output

```
 step        | visitors
 /           | 12500
 /pricing    | 3200
 /signup     | 890
 /thank-you  | 234
```

With `--format json`:

```json
[
  { "step": "/", "visitors": 12500 },
  { "step": "/pricing", "visitors": 3200 },
  { "step": "/signup", "visitors": 890 },
  { "step": "/thank-you", "visitors": 234 }
]
```

## How It Works

Each step queries the count of distinct visitors (by IP hash) who visited that page during the time range. This is a simple funnel where each step is counted independently (not strictly sequential).

For strict sequential funnel analysis, use the SQL interface:

```bash
zzz analytics sql "
  WITH step1 AS (
    SELECT DISTINCT ip_hash FROM request_logs
    WHERE path = '/' AND is_bot = false AND status_code = 200
  ),
  step2 AS (
    SELECT DISTINCT ip_hash FROM request_logs
    WHERE path = '/pricing' AND ip_hash IN (SELECT ip_hash FROM step1)
  ),
  step3 AS (
    SELECT DISTINCT ip_hash FROM request_logs
    WHERE path = '/signup' AND ip_hash IN (SELECT ip_hash FROM step2)
  )
  SELECT
    (SELECT COUNT(*) FROM step1) as homepage,
    (SELECT COUNT(*) FROM step2) as pricing,
    (SELECT COUNT(*) FROM step3) as signup
"
```
