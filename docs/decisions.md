# Decisions

Why the site is built the way it is. Newest decisions go at the bottom. If you change one of these, update this file in the same commit.

## 1. Laravel for Rust, served on Laravel Cloud (Dec 2026)

The site used to be a Jekyll site (al-folio theme) on GitHub Pages, in `abbasali/abbasali.github.io` (renamed to `abbasali/abbasali-jekyll` on 2 Dec 2026). It was ported to Laravel for Rust 0.1 (beta) when it came out.

- It runs as a server on Laravel Cloud, production environment only. We chose not to build a static export, even though the framework could be used that way.
- The domain is `abbasali.net`.

## 2. No database, no CMS

Content is a handful of files that change a few times a month, so a database or admin panel would only add moving parts.

- `laravel-rust` is built with `default-features = false, features = ["minijinja"]`, so there's no database, Inertia, Redis or SQS code.
- Sessions use the `cookie` driver, the cache is `memory` and the queue is `sync` (see `.env.example`).
- Don't add a database feature unless a real need comes up (comments, a contact form that stores messages, and so on).

## 3. Content lives in `resources/content`

- `site.yaml`: name, tagline, meta description, nav, socials, home highlights, home experience list, Google Analytics ID, Giscus settings.
- `home.md`: the about text on the home page.
- `posts/YYYY-MM-DD-slug.md`: blog posts at `/blog/YYYY/slug/`. Front matter: `title`, `date`, `description`, `tags`, optional `comments: false`.
- `news/YYYY-MM-DD-slug.md`: news items. Front matter: `title`, `date`. The slug without the date is the anchor on `/news/`.
- `pages/slug.md`: standalone pages at `/slug/` (`teaching`, `speaking`).
- `resume.json`: JSON Resume, rendered at `/cv/`.

`src/content` loads all of it into memory. In debug mode it reloads on every request so edits show up on refresh. In production it's read once, so publishing means redeploying.

The folder sits under `resources/` because Laravel Cloud ships `resources/` next to the binary, the same as `resources/views`.

## 4. Server-rendered MiniJinja views, almost no JavaScript

We use MiniJinja views instead of the Inertia + React starter: it's a content site, and plain HTML is better for SEO and speed.

The only JavaScript is `resources/js/app.ts`:

- the theme toggle
- the CV print button

Plus two inline scripts in the layout:

- one that sets the theme before paint
- Google Analytics, loaded in production only

## 5. Design: "B — Developer", light and dark

The user chose mockup B (dark, mono labels, highlights strip) from three options, asked for a light version too, and wanted a smaller profile photo than the mockup.

- Colours are CSS variables in `resources/css/app.css`, with light values on `:root` and dark values on `.dark`.
- Dark mode is the `.dark` class on `<html>`: the saved choice wins, otherwise it follows `prefers-color-scheme`.
- Tailwind v4. Fonts: Inter and JetBrains Mono from Bunny Fonts.
- The photo is the GitHub avatar, saved as `public/images/abbas.jpg` and shown at 128–160px.

## 6. Markdown with comrak, code highlighting with syntect CSS classes

- Code blocks get `hl-` CSS classes rather than inline colours, so one stylesheet can cover both themes.
- `laravel highlight:css` writes `resources/css/highlight.css` from the `InspiredGitHub` (light) and `base16-ocean.dark` (dark) themes. That file is generated, so don't edit it by hand.
- Markdown is trusted (it's our own files), so raw HTML is allowed in it.

## 7. URLs and redirects

- The URLs that already worked on Jekyll keep working: `/`, `/blog/`, `/blog/2025/php-laravel-journey/`, `/news/`, `/cv/`, `/teaching/`, `/feed.xml`, `/sitemap.xml`.
- The router treats `/blog` and `/blog/` as the same route. Never register both; it fails at startup with "registered twice".
- Old Jekyll pages that no longer exist get a 301:
  - year, tag and category pages redirect to `/blog/`
  - `/news/{slug}/` redirects to `/news/#{slug}`
  - `/books/` redirects to `/`
- Content pages are served by the route fallback (`pages::show`), not by a `/{page}/` route. A catch-all route would win over static files such as `/robots.txt` and `/favicon.png`, while the fallback runs only after `public/` has been checked.

## 8. CV "Download PDF" uses the browser's print dialog

We chose this over generating a PDF on the server, which would need Typst or headless Chrome in the build, or over keeping a PDF file by hand, which goes stale.

- The print stylesheet in `app.css` always prints the light palette on A4.
- It hides the nav, footer and buttons, and keeps entries from splitting across pages.
- Links print as plain URLs.

## 9. Comments use Giscus on this repo

Giscus stores comments as GitHub Discussions in `abbasali/abbasali-rust`, category "Announcements", mapped by post title. Only maintainers and the Giscus app can start discussions in that category.

The Giscus GitHub app must have access to this repo (github.com/apps/giscus → Configure). The old Jekyll repo had no comments, so nothing was moved (checked 2 Dec 2026).

## 10. No email address on the site, for now

A privacy check blocked writing the email address into the content files. If the owner wants it published, they add it themselves:

1. Add an `email` field to `site.yaml`.
2. Add a `pub email: String` field to `Site` in `src/content/mod.rs`.
3. Add a `mailto:` entry under `socials`.

## 11. Content facts and where they came from

Only publish facts the owner confirmed or that his own sites state. Don't invent numbers.

| Fact | Source |
| --- | --- |
| Working since 2004 (Sanisoft, Apr 2004 – Jun 2012). Ranium started 2012, team of 30, 120+ projects, 100+ clients | The owner. Where ranium.in disagreed, the larger numbers were used |
| Title "Director" at Ranium | The owner |
| Adjunct Professor, School of Computer Science and Engineering, Ramdeobaba University, Nagpur, since 2025 | The owner |
| Laracon India editions: 2023 Ahmedabad, 2024 Udaipur, 2025 Gandhinagar, 2026 Ahmedabad (31 Jan – 1 Feb), 2027 Goa (20–21 Mar 2027) | laracon.in archive pages |
| Laravel Nagpur: 78 meetups since 24 Feb 2019 | laratix.com/o/laravel-nagpur/past-events |
| The owner's meetup talks (14) | The owner's own list |
| Other talks: WordCamp Nagpur 2022 and GNUnify 2010 (Pune, 19–20 Feb) | The owner |
| Laratix launched 15 Sep 2026. Closed source; Laracon India sells tickets on it | The owner |
| Spluno is Ranium's product on iOS, watchOS and Android. The owner built the Apple apps; another developer built Android. Don't over-stress Swift | The owner |
| Evalyst is open source (github.com/abbasali/evalyst) | The owner |
| He is learning Rust and Laravel Rust; this site is his first Rust project | The owner |
| Client projects are described without client names | The owner |
| Forge to Laravel Cloud post (Dec 2026): migration facts, dates and costs. The client stays anonymous. Laravel approved the post through the Laravel Cloud Writer Program | The owner, the client's Laravel Cloud usage for the billing period from 21 Nov 2026, and Laravel's review |
| Certificates and the Sphinx book are dropped from the resume | The owner |

## 12. Writing style

Content is in plain, first-person language: short sentences, everyday words, and no marketing phrases ("visionary", "passionate", "leverage", "journey"). The meta description is the one place that uses the third person.

Draft new content in chat, get the owner's OK, then write the files.

## 13. Laravel Cloud setup (Dec 2026)

- **Application:** organisation Ranium Systems, application `abbasali.net`, environment `production`, region `ap-southeast-1` (Singapore). It deploys from `abbasali/abbasali-rust`, branch `main`, and push-to-deploy is on.
- **Cloud address:** https://abbasali.laravel.cloud (renamed from the generated one). It stays available beside the custom domain, but canonical links always point at `site.url` (abbasali.net).
- **Build:** `npm ci --audit false`, `npm run build`, `cargo build --release`.
- **Start:** `/var/www/bin/abbasali-rust`. Laravel Rust listens on IPv6 `::` and Cloud's `PORT` by itself when `LARAVEL_CLOUD` is set, so don't set `SERVER_HOST` or `SERVER_PORT`. There are no migrations, so there's no deploy command.
- **Environment variables:**
  - set by us: `APP_NAME`, `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL=https://abbasali.net`, `SESSION_DRIVER=cookie`, `CACHE_STORE=memory`, `QUEUE_CONNECTION=sync`
  - set by Cloud: `APP_KEY`
- **Hibernation** is on. The Rust binary starts fast, so cold starts are short.
- **Trusted hosts:** production rejects hosts it doesn't trust. `src/app.rs` trusts the `APP_URL` host, its subdomains (so `www` works) and `*.laravel.cloud` (the vanity domain).
- **Domain:**
  - DNS for `abbasali.net` is on Cloudflare, DNS only.
  - The domain was added with pre-verification and no downtime, and `www` redirects to the root.
  - Keep the `_acme-challenge` CNAMEs forever (DNS only): Cloud uses them to renew certificates.
- **Cutover:** on 2 Dec 2026 the root and `www` were switched from the GitHub Pages A records to CNAMEs for `to.laravel.cloud`, DNS only. `abbasali.net` is the environment's primary domain. The certificate (Google Trust Services) renews through the `_acme-challenge` records.
- **Old site:** turned off on 2 Dec 2026. GitHub won't disable Pages on a `username.github.io` repo or while a `gh-pages` branch exists, so the repo was renamed to `abbasali/abbasali-jekyll`, its "Deploy site" workflow was disabled and the `gh-pages` branch was deleted. Pages is now off and abbasali.github.io returns 404. The repo is kept for history only; nothing depends on it.
- **Domain verification:** `abbasali.net` stays verified under the GitHub account's Pages settings (github.com/settings/pages). Keep it there so no one else can claim the domain for their own Pages site.
