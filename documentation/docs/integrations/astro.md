# Astro Integration

zzz is designed to run as a sidecar alongside Astro in hybrid (SSR) mode. Astro handles content rendering; zzz handles analytics.

## Architecture

```
Browser ──► Reverse Proxy (nginx/Caddy)
               ├── /api/analytics/*  ──► zzz collector (port 3001)
               ├── /analytics.js     ──► zzz collector (port 3001)
               └── /*                ──► Astro (port 4321)
```

## Setup

### 1. Start the Collector

```bash
zzz serve --config zzz.toml
```

### 2. Add Tracking to Astro

In your base Astro layout (e.g., `src/layouts/Base.astro`):

```astro
---
// src/layouts/Base.astro
---
<html>
  <head>
    <meta charset="utf-8" />
    <title>{Astro.props.title}</title>
  </head>
  <body>
    <slot />
    <script
      src="http://localhost:3001/analytics.js"
      data-endpoint="http://localhost:3001/api/analytics"
      data-consent-mode="exempt"
      async
      defer></script>
  </body>
</html>
```

For production, use your domain:

```html
<script
  src="https://your-domain.com/analytics.js"
  data-endpoint="https://your-domain.com/api/analytics"
  async defer></script>
```

### 3. Configure CORS

In `zzz.toml`, allow your Astro origin:

```toml
[cors]
allowed_origins = [
  "http://localhost:4321",        # Astro dev
  "https://your-domain.com"       # Production
]
```

### 4. Reverse Proxy

#### Caddy

```
your-domain.com {
    handle /api/analytics/* {
        reverse_proxy localhost:3001
    }
    handle /analytics.js {
        reverse_proxy localhost:3001
    }
    handle {
        reverse_proxy localhost:4321
    }
}
```

#### Nginx

```nginx
server {
    server_name your-domain.com;

    location /api/analytics/ {
        proxy_pass http://127.0.0.1:3001;
    }

    location = /analytics.js {
        proxy_pass http://127.0.0.1:3001;
    }

    location / {
        proxy_pass http://127.0.0.1:4321;
    }
}
```

### 5. Same-Origin Setup (Simpler)

If you proxy all traffic through the reverse proxy, the tracking script can use relative URLs:

```html
<script src="/analytics.js" async defer></script>
```

The `data-endpoint` defaults to `/api/analytics` when omitted, so this works out of the box with the reverse proxy routing shown above.

## Astro Hybrid Mode

zzz pairs naturally with Astro's hybrid rendering mode, where most pages are pre-rendered (static) but some routes use SSR. The collector runs independently, so it works with any Astro rendering mode:

- **Static** -- analytics.js sends events from the browser
- **SSR** -- same; analytics.js handles all client-side tracking
- **Hybrid** -- same; no difference from zzz's perspective

## Querying from Astro

You can query zzz from Astro's server-side code for dynamic analytics widgets:

```astro
---
// src/pages/admin/dashboard.astro
const res = await fetch('http://localhost:3001/api/v1/analytics/overview?range=7d', {
  headers: { 'Authorization': 'Bearer your-key' }
});
const analytics = await res.json();
---
<h1>Dashboard</h1>
<p>Page views (7d): {analytics.total_pageviews}</p>
<p>Unique visitors: {analytics.unique_visitors}</p>
```
