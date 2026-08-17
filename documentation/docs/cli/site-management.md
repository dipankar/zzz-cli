# Site Management

zzz supports managing multiple sites from a single CLI installation. Sites are registered in `~/.zzz/config.toml`.

## Adding a Site

```bash
zzz site add mysite \
  --name "My Production Site" \
  --domain example.com \
  --collector-url https://collector.example.com:3001 \
  --api-key your-secret-key
```

The first site added becomes the default automatically.

## Listing Sites

```bash
zzz site list
```

Output:

```
 alias   | name               | domain          | default | gsc   | bing
 mysite  | My Production Site | example.com     | true    | false | false
 blog    | Tech Blog          | blog.example.com| false   | true  | false
```

## Switching Default Site

```bash
zzz site switch blog
```

All subsequent commands without `--site` will target `blog`.

## Using --site Flag

Override the default for a single command:

```bash
zzz --site blog analytics overview
zzz --site mysite analytics pages
```

## Checking Connectivity

```bash
zzz site status
```

This contacts the collector and reports:

- Connection status
- Health check results
- Database stats
- Whether GSC and Bing are configured

## Removing a Site

```bash
zzz site remove blog
```

If the removed site was the default, the next available site becomes the default.

## Manual Configuration

You can also edit `~/.zzz/config.toml` directly:

```toml
[settings]
default_site = "mysite"

[sites.mysite]
name = "My Production Site"
domain = "example.com"
collector_url = "https://collector.example.com:3001"
api_key = "your-secret-key"

[sites.mysite.gsc]
property_url = "sc-domain:example.com"

[sites.mysite.bing]
api_key = "bing-api-key"
site_url = "https://example.com"
```
