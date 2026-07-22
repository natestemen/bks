# Personal Library

A small web app for hosting a physical book library online: friends browse the
catalog and request to borrow books via a shared link (no accounts), and the
owner manages the catalog and loans through an admin area.

Built with Rust (Axum + Askama + htmx) and SQLite.

## Local development

Prerequisites: Rust (`cargo`), `sqlite3` CLI (optional, handy for inspecting
the dev database).

1. Copy the example env file and fill it in:

   ```sh
   cp .env.example .env
   ```

2. Generate an admin password hash and paste it into `.env` as
   `ADMIN_PASSWORD_HASH` (wrap it in single quotes — the hash contains `$`
   characters that would otherwise be interpreted as variable references):

   ```sh
   cargo run --bin hash_password -- 'your-password-here'
   ```

3. Run the app. Migrations run automatically against `dev.db` on startup:

   ```sh
   cargo run --bin book
   ```

4. Visit `http://localhost:3000` for the public catalog, and
   `http://localhost:3000/admin` to log in and manage books/requests/loans.

### Email notifications (optional)

Requesters get an email when their request is approved or declined, sent via
[Resend](https://resend.com). This is optional — leave `RESEND_API_KEY` and
`EMAIL_FROM` unset in `.env` and the app runs fine without it (it just logs
that notifications are disabled, and silently skips sending).

To enable it: sign up at Resend, verify a sending domain (add the DNS records
they give you, takes a few minutes), create an API key, and set:

```
RESEND_API_KEY=re_...
EMAIL_FROM=Library <library@yourdomain.com>
```

`EMAIL_FROM` must be an address on the domain you verified. Note this only
sends when the requester's contact info looks like an email address — if
they left a phone number instead, notification is silently skipped since
there's nothing to email.

## Deploying to a VPS

This ships as a Docker Compose stack: the app container plus Caddy as a
reverse proxy, which automatically provisions and renews HTTPS via Let's
Encrypt.

1. Point your domain's DNS at the VPS, and edit `Caddyfile` to use that
   domain instead of the placeholder.

2. On the VPS, create a `.env` file next to `docker-compose.yml` with:

   ```
   ADMIN_USERNAME=admin
   ADMIN_PASSWORD_HASH='<hash from cargo run --bin hash_password -- ...>'
   # Optional -- omit to leave email notifications disabled.
   RESEND_API_KEY=re_...
   EMAIL_FROM=Library <library@yourdomain.com>
   ```

   (Docker Compose reads this `.env` to fill in the `${...}` references in
   `docker-compose.yml`. `DATABASE_URL`, `PORT`, and `SESSION_SECURE` are
   already set directly in that file.)

3. Build and start:

   ```sh
   docker compose up --build -d
   ```

The SQLite database lives on the `library-data` Docker volume, so it
survives container rebuilds/restarts. Back it up by copying that volume
(or `docker compose exec app sqlite3 /data/library.db ".backup /data/backup.db"`).

## Project layout

- `src/db/` — SQLite queries and models (books, loan requests, loans)
- `src/routes/public.rs` — catalog browsing and borrow requests (no auth)
- `src/routes/admin/` — book management, request approval, loan tracking (session-authenticated)
- `src/isbn/` — ISBN lookup via Open Library, falling back to Google Books
- `templates/` — Askama HTML templates; `templates/partials/` are htmx-swapped fragments
- `migrations/` — SQLite schema migrations, embedded into the binary at compile time
