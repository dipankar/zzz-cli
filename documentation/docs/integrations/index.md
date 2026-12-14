# Integrations

zzz integrates with external services to provide a unified view of your site's performance.

## Site Frameworks

- [Astro](astro.md) -- run zzz as a sidecar alongside Astro in hybrid mode

## Search Engines

- [Google Search Console](google-search-console.md) -- organic search performance, indexing status (planned)
- [Bing Webmaster Tools](bing-webmaster.md) -- Bing search performance (planned)

## Data Combining (planned)

`zzz combine` and `zzz analytics pull` are not implemented yet; the commands below show the intended workflow.

The `zzz combine` command joins data from your collector analytics with webmaster data, giving you a unified view of page performance across traffic sources:

```bash
# Pull data from all sources
zzz analytics pull
zzz gsc pull
zzz bing pull

# Combined view
zzz combine pages --range 30d
zzz combine overview --range 30d
```

## Multi-Site

- [Multi-Site Setup](multi-site.md) -- managing multiple domains from one CLI
