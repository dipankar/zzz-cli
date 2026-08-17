# Tracking Script (analytics.js)

The zzz collector includes a lightweight tracking script that captures client-side analytics. It has zero dependencies and uses the Beacon API for reliable delivery.

## Installation

Add the script tag to your site's HTML:

```html
<script
  src="https://your-collector.com/analytics.js"
  data-endpoint="https://your-collector.com/api/analytics"
  async defer></script>
```

The `data-endpoint` attribute tells the script where to send events. If omitted, it defaults to `/api/analytics` (same origin).

The collector serves the script at `GET /analytics.js`.

## What It Tracks

### Page Views
Sent immediately on page load. Includes session ID, page path, referrer, and user agent.

### Scroll Depth
Fires at 25%, 50%, 75%, and 100% scroll milestones. Each milestone fires once per page load.

### Time on Page
Fires at 10s, 30s, 60s, 120s, and 300s intervals while the user remains on the page. A final event with the total time is sent on page unload.

### Link Clicks
Captures clicks on all `<a>` elements. Distinguishes between internal and external links. Records the href and link text (truncated to 100 characters).

## Session Management

Sessions are identified by a random UUID stored in `sessionStorage`. This means:

- Sessions are per-tab (not shared across tabs)
- Sessions end when the tab is closed
- No cookies are used
- No data persists across sessions

## Site Identification

The script automatically sets `site_id` to `window.location.hostname`. This allows a single collector to track multiple domains.

## Event Delivery

Events are sent using `navigator.sendBeacon()` for reliability (events survive page navigation). Falls back to `fetch()` with `keepalive: true` if Beacon API is unavailable.

## Privacy

- No cookies
- No fingerprinting
- No cross-site tracking
- Session data stored only in sessionStorage (cleared on tab close)
- IP addresses are hashed server-side (SHA-256)

## Custom Events

The script does not currently expose a public API for custom events. To track custom events, send them directly to the collector API:

```javascript
fetch('/api/analytics/event', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    session_id: sessionStorage.getItem('zzz_session_id'),
    site_id: window.location.hostname,
    page_path: window.location.pathname,
    event_type: 'custom_event',
    event_data: { action: 'signup_click', plan: 'pro' }
  })
});
```
