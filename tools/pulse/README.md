# Community Pulse · optional check-ins

The launcher, README and player site open one [Community Pulse page](https://jthmz.github.io/Vice-Visor/pulse/).
Stars and downloads come directly from GitHub. The repository visitor chart is a dated snapshot.
To refresh it, a maintainer with access to [repository traffic](https://docs.github.com/en/rest/metrics/traffic#get-page-views)
can run **tools/pulse/Update-Traffic.ps1** with the signed-in GitHub CLI. Review and commit
only the aggregate file **docs/pulse/traffic.json**. Readers do not need a GitHub account.

This folder is an **undeployed** backend. The static Pulse page can show GitHub counts on its own. A visitor counter needs a separate HTTPS endpoint. Keep the page’s endpoint empty until someone has reviewed the privacy text, the project’s quotas and the deployment.

## What a count means

One participating browser can check in from several tabs. Every check-in carries a random token shared by those tabs for the current UTC day. A return through a different link adds the browser to that surface’s daily total, while the five-minute count still includes it once. A new browser, a reset token or a new day can give a person another count. These are approximate browser visits. They say nothing about who is running the game.

| Route | Contract |
| --- | --- |
| `POST /check-in` | After opt-in, send JSON with `surface` and `token`. Include `region` only by choice. Success is HTTP 204. |
| `POST /forget` | Same JSON. Removes the token from **all** of today’s counts. Repeating the request also returns 204. |
| `GET /summary` | Public JSON. No check-in required. The worker never stores a visit for a read. |

The supported entry labels are `site`, `guides` and `launcher`. They describe the link that opened the **same** GitHub Pages screen. Only that screen should send requests. Do not transfer an ID from another origin or put it in a link. Generate 16 random bytes with Web Crypto, encode as 32 lowercase hex characters and rotate at midnight UTC. Use `Content-Type: application/json`, omit credentials and referrers, and send only while the visitor wants to participate. A visible page can refresh about every two minutes. Identical check-ins within 15 seconds share one reading.

Omit `region` or send `null` to clear the previous selection. A visitor can select **North America**, **South America**, **Europe**, **Africa**, **Asia** or **Oceania**. Never infer it from an IP, locale, clock or device. Stop all check-ins and finish in-flight requests before sending **Forget**. If that request fails, tell the visitor the server could not confirm removal.

Example response with fictional counts

```json
{
  "schema": 1,
  "windowSeconds": 300,
  "active": 7,
  "asOf": 1767276000000,
  "dailyBySurface": { "site": 8, "guides": 4, "launcher": 2 },
  "regionBands": { "Europe": "5–9" }
}
```

`asOf` is server UTC time in milliseconds. Only opted-in regions of **active** tokens appear, in bands of 5–9, 10–24, 25–49, 50–99 and 100+. Smaller groups are omitted. Daily totals can decrease after Forget. All counters reset at midnight UTC, including the active window.

## Data and limits

- The edge validates at most 256 bytes of JSON, hashes the random token with the UTC day and sends only a normalized operation to one [SQLite Durable Object](https://developers.cloudflare.com/durable-objects/best-practices/access-durable-objects-storage/). Each row holds the hash, last recorded time, three entry flags and optional region. No visit history, IP address, cookie, user agent, precise location, account or raw token is stored by this code.
- A [midnight alarm](https://developers.cloudflare.com/durable-objects/api/alarms/) deletes old rows even without a new visit. A new day’s first read or write also purges them. Delayed alarms, service failures and exhausted quotas can delay physical deletion. Forget removes the current row from the active database. Cloudflare processes network metadata and [offers database recovery for up to 30 days](https://developers.cloudflare.com/durable-objects/best-practices/access-durable-objects-storage/). Review provider retention before launch.
- There is no application logging. [Worker observability](https://developers.cloudflare.com/workers/observability/logs/workers-logs/) is disabled. Keep request tracing, live tails, external analytics and request-body logging off.
- Browser writes require the exact origin `https://jthmz.github.io`. CORS applies to the whole origin. It cannot restrict a specific path or authenticate clients. Anyone could simulate a check-in. Do not use these numbers for awards, rankings or identity checks.
- The [rate limit](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/) allows roughly 120 requests per minute per route per Cloudflare location. Separate buckets keep reads and check-ins from consuming the Forget bucket. The database accepts 2,048 distinct tokens at a time. A full table still permits refreshes and deletion. Rate limits and capacity return 429. An unavailable service returns 503. Show an unavailable state on errors. A 409 on check-in means the day changed in transit.

## Offline check

From this folder with Node 22.22 or compatible, run

```sh
node --check worker.mjs
node --experimental-sqlite --test test.mjs
```

The tests run the production SQL against an in-memory SQLite database, with a fake clock, account bindings and alarms. They use no internet, account, credentials, package install or persistent storage. They do not run Cloudflare’s runtime or verify its billing.

## Optional hosting

Cloudflare currently lists **100,000 requests per day and 10 ms CPU per invocation** on [Workers Free](https://developers.cloudflare.com/workers/platform/pricing/). Its separate [Durable Objects Free limits](https://developers.cloudflare.com/durable-objects/platform/pricing/) include 100,000 requests and 13,000 GB-seconds daily, five million SQLite row reads and 100,000 row writes daily, and 5 GB total storage. Other projects on the account can use those allowances.

For example, 20 continuously visible pages each posting every two minutes and reading every minute make 43,200 Worker requests per day before preflights, extra refreshes, retries and other traffic. Budget separately for object requests, alarms and database work. Limits can interrupt service. Workers Paid starts at **US$5 per month** with usage charges above included allowances. Recheck pricing and account configuration before deployment.

1. Choose a Workers Free account, check shared quota use, and review the project name and numeric rate-limit namespace for conflicts. This configuration uses one [SQLite class export](https://developers.cloudflare.com/durable-objects/reference/durable-objects-migrations/). Use a current Wrangler with support for `exports` and `ratelimits`. No application secrets or GitHub credentials are needed.
2. In this directory, use your reviewed Wrangler installation to check the bundle with `wrangler deploy --dry-run`. Only when authorized, run `wrangler deploy`. This creates a public Worker and its Durable Object namespace. Keep preview URLs off. Verify the HTTPS origin and inspect the actual quotas and logging controls.
3. Check the public `/summary` response and a consenting browser’s check-in and Forget. Include a cross-origin rejection and a UTC day change. Do not publish a URL that has failed these checks.
4. After review, set `const endpoint = "";` in [participate.js](../../docs/pulse/participate.js) to the reviewed HTTPS origin without a trailing slash. Add **only that origin** to the existing `connect-src` in [index.html](../../docs/pulse/index.html). Keep the existing GitHub restrictions. Publish both changes together. Verify that declining participation sends no token.
5. To switch off, restore the empty endpoint and remove the origin from the policy. Give existing pages time to stop and allow cleanup before retiring the service. Review [namespace lifecycle](https://developers.cloudflare.com/durable-objects/reference/durable-objects-migrations/) before deleting anything.
