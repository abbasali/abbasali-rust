---
title: Migrating a live Laravel application from Forge to Laravel Cloud
date: "2026-12-21"
description: How we moved a live Laravel app, its database and its files from Forge to Laravel Cloud with less than 15 minutes of downtime.
tags: [laravel, laravel-cloud, forge, devops]
---

*Ad: Laravel gave me $100 in Cloud credits for writing this post, but the views are my own.*

In November we moved a client's Laravel app off Forge and onto Laravel Cloud. It's a live product for a US higher-education platform: paying users, Stripe billing through Spark (Laravel's paid billing portal for SaaS apps) and Cashier (Laravel's Stripe billing package), queued jobs, scheduled syncs with two partner APIs, and a few years of uploaded files. The move took less than 15 minutes of downtime, and few users, if any, noticed.

This post covers how we did it: the setup, the script that moved the data, the rehearsal, and the two things that tripped us up.

## Where we started

The app ran on two EC2 servers managed by Forge, one for production and one for staging, with Envoyer, Laravel's zero-downtime deployment service, handling deployments. Both servers ran all day, every day. The client paid for the two servers, plus Forge and Envoyer subscriptions.

The servers were old. Production ran PHP 8.1 on Ubuntu 20.04. In October a PHP remote code execution advisory came out, and no packaged fix existed for PHP 8.1 on that Ubuntu release. We applied the config mitigations the advisory listed, but they were partial. Patching the box by hand would have meant building PHP from source on a server that hadn't rebooted in years.

At the same time, my team was upgrading the app from Laravel 9 to Laravel 13, with Spark and Cashier along for the ride. We wanted the upgraded app on PHP 8.5, the latest stable release, not just the minimum Laravel 13 supports. So we needed a new server either way, and I didn't want to hand the client another box to babysit. We picked Laravel Cloud.

## Build the destination first

I created the Cloud production environment on 22 October, two weeks before go-live. Nothing pointed at it yet, so we could break it as often as we liked.

The app needs:

- A MySQL 8.4 database. On Cloud, one cluster holds a production database and, later, a staging one.
- A Valkey cache for cache and sessions.
- Two Cloudflare R2 buckets per environment: a private one for uploads like resumes, and a public one for files the browser loads straight from the bucket.

You create each resource in the Cloud dashboard and attach it to the environment. Cloud injects the connection details as environment variables, so you don't copy hostnames and passwords around.

### The build command and Spark

The first deploy failed at `composer install`. Spark lives in a private Composer repository, and the build has no `auth.json`. The fix is two env vars on the environment, `SPARK_USERNAME` and `SPARK_API_TOKEN`, and one extra line at the top of the build command:

```shell
composer config http-basic.spark.laravel.com "$SPARK_USERNAME" "$SPARK_API_TOKEN"
composer install --no-dev --no-interaction --prefer-dist --optimize-autoloader
npm ci --audit false
npm run build
```

The deploy command runs the migrations:

```shell
php artisan migrate --force
```

Push to deploy is on, so a merge to `main` ships. Cloud also purges its edge cache on each deploy, which saves you from serving stale assets after a release.

### The fix we hit: Valkey wants a username

Once the build passed, every page returned a 500. The log said `WRONGPASS`.

Laravel Cloud's Valkey cache authenticates with a username and a password. The app's `config/database.php` dated from an older Laravel version and only passed the password. Cloud injects `REDIS_USERNAME`, but nothing read it. Radhika on my team tracked it down and added one line to each Redis connection:

```php
'default' => [
    'url' => env('REDIS_URL'),
    'host' => env('REDIS_HOST', '127.0.0.1'),
    'username' => env('REDIS_USERNAME'),
    'password' => env('REDIS_PASSWORD'),
    'port' => env('REDIS_PORT', '6379'),
    'database' => env('REDIS_DB', '0'),
],
```

The `cache` connection got the same line. The Laravel app skeleton added the `username` key in March 2022, partway through Laravel 9. If your app was created before then, check this file before your first Cloud deploy.

## Queues and the scheduler, without servers

On Forge, a daemon ran `queue:work` and a cron entry ran `schedule:run`. If the daemon died, jobs piled up until someone noticed.

On Cloud we use Managed Queues. The app has two queues, `default` and `email`, and each one is its own managed queue that scales from zero to three workers. Cloud adds a `cloud` queue connection and sets `QUEUE_CONNECTION=cloud` for you. A `QUEUE_CONNECTION` you set yourself [overrides it](https://laravel.com/cloud/docs/queues), so we deleted the one we had carried over from Forge. If you copy your Forge env vars across, delete that line too, or your jobs will keep going to the old connection. The jobs didn't change. `dispatch()` works the same as before.

The scheduler runs on a small separate instance with the scheduler switch turned on. It runs the same three commands as before: a daily Mailchimp retry, and two badge syncs every fifteen minutes with `withoutOverlapping()`. I didn't touch `app/Console/Kernel.php`.

## The migration script

The app was ready. The data was still on Forge: the MySQL database and a few years of uploaded files sitting on the EC2 disk.

We wrote a bash script and ran it on the Forge server. It read a temporary env file, dumped the production database, restored it into the Cloud database, and copied the storage files into R2. The Forge server is gone now, and the script went with it. Below is a cut-down version of it, rebuilt from memory.

```bash
#!/usr/bin/env bash
set -euo pipefail

# A temporary env file with only what this script needs. chmod 600, deleted after go-live.
source /home/forge/migrate-to-cloud.env

DRY_RUN="${DRY_RUN:-1}"
DUMP="/home/forge/cutover-$(date +%Y%m%dT%H%M%S).sql.gz"

# Fail-safe: only ever write to the Cloud cluster we expect.
case "$CLOUD_DB_HOST" in
  *.public.db.laravel.cloud) ;;
  *) echo "Refusing: $CLOUD_DB_HOST is not a Laravel Cloud host"; exit 1 ;;
esac

# 1. Dump production without locking tables.
mysqldump --single-transaction --set-gtid-purged=OFF \
  -h "$FORGE_DB_HOST" -u "$FORGE_DB_USER" "$FORGE_DB_NAME" | gzip > "$DUMP"

# Fail-safe: a dump without mysqldump's completion line is truncated.
zcat "$DUMP" | tail -n 1 | grep -q 'Dump completed' || { echo "Dump is incomplete"; exit 1; }

if [ "$DRY_RUN" = "1" ]; then
  echo "Dry run: dump OK, skipping restore"
else
  # 2. Restore into the Cloud database.
  zcat "$DUMP" | mysql -h "$CLOUD_DB_HOST" -u "$CLOUD_DB_USER" "$CLOUD_DB_NAME"
fi

# 3. Copy storage files to R2. rclone skips files that are already there.
RCLONE_FLAGS=(--checksum --transfers 16)
if [ "$DRY_RUN" = "1" ]; then
  RCLONE_FLAGS+=(--dry-run)
fi
rclone copy /home/forge/app/storage/app/private r2:"$R2_PRIVATE_BUCKET" "${RCLONE_FLAGS[@]}"
rclone copy /home/forge/app/storage/app/public r2:"$R2_PUBLIC_BUCKET" "${RCLONE_FLAGS[@]}"

# 4. Fail-safe: compare row counts on the busiest tables.
if [ "$DRY_RUN" = "1" ]; then
  echo "Dry run: nothing restored, skipping row counts"
  exit 0
fi
for table in users profiles subscriptions; do
  src=$(mysql -N -h "$FORGE_DB_HOST" -u "$FORGE_DB_USER" "$FORGE_DB_NAME" -e "SELECT COUNT(*) FROM $table")
  dst=$(mysql -N -h "$CLOUD_DB_HOST" -u "$CLOUD_DB_USER" "$CLOUD_DB_NAME" -e "SELECT COUNT(*) FROM $table")
  [ "$src" = "$dst" ] || { echo "Row count mismatch on $table: $src vs $dst"; exit 1; }
done
```

Passwords stayed out of the command lines. The real script put them in a `~/.my.cnf`-style file with `chmod 600`, and an rclone config held the R2 keys.

### Opening the database for a while

The EC2 server lived in AWS, and the Cloud database had no way in from outside Cloud. For the move, I turned on public access for the Cloud database cluster, ran the script, and turned it off again. The database has been private since go-live. If you do the same, keep the window short and use a strong password.

## The rehearsal and the cutover

We ran the full script on 5 November, one day before go-live, with no DNS change. The old site kept serving users the whole time. That run copied every storage file into R2, which took the longest, and it proved the restore worked on a production-sized database. Afterwards we smoke tested the whole app on its `laravel.cloud` domain, admin panel included.

Go-live was 6 November. The steps:

1. Put the Forge site into maintenance mode with `php artisan down`, and stop its queue workers and scheduler.
2. Run the script. The dump and restore took about 10 minutes. rclone found that it had already copied almost every file, so it only uploaded one day of new ones.
3. Switch DNS to Cloud.
4. Turn off public access on the Cloud database.

Total downtime was under 15 minutes. We did it during the day in India, which is the middle of the night in the US, where nearly all the users are. I doubt anyone noticed.

## What tripped us up after go-live

One of the partner APIs the app calls sits behind Cloudflare. After go-live, its bot check started answering our server's requests with a "Just a moment…" challenge page instead of JSON. We caught it in our own testing. A badge that should have updated didn't, and when we checked, the badge sync had failed. The partner had allowlisted the Forge server's IP. Cloud [publishes its outbound IP addresses](https://laravel.com/cloud/docs/network#ip-addresses) for each region, so we could have sent them that list. But it holds more than one address, and the addresses can change.

To keep it simple, we agreed with the partner to drop the IP allowlist and rely on the API keys instead, with regular key rotation. If your app calls a third-party API protected by Cloudflare or an IP allowlist, ask the provider about it before you move.

## What it costs now

Before, the client paid for two EC2 servers running around the clock, plus Forge and Envoyer. Staging cost the same at 3 a.m. as it did during a release.

Cloud bills by usage, and parts of the setup scale to zero:

- Staging's app hibernates after five minutes without a request and wakes on the next one. We moved staging to Cloud on 11 November, after production settled.
- In production the app instance stays on, because we don't want a user on the production site to wait for a cold start, even for a few milliseconds. The database and the cache can sleep when idle, but the scheduler wakes them every 15 minutes for the badge syncs, and `withoutOverlapping()` takes its lock in the cache. So far this billing period, the cache has been awake about 70% of the time and the database about 60%.
- Each managed queue drops to zero workers when its queue is empty.

On Forge, the client paid $50 to $60 a month for servers and subscriptions. On Cloud, the bill comes to $30 to $40 a month. Here is roughly how a month breaks down, projected from the current billing period:

- Growth plan: $20
- App compute for production and staging: about $10
- MySQL: about $5.50
- Valkey cache: about $4.50
- The backup app: about $0.20
- R2 storage: under a cent so far
- Usage credits included in the plan: minus $5

That comes to about $35. Usage alone is about $20, and the plan's $5 of monthly credits comes off that before you pay.

## Backups that live outside Cloud

Cloud takes daily snapshots of the database and can [keep them for 1 to 30 days](https://laravel.com/cloud/docs/resources/databases/laravel-mysql#database-backups). We chose seven. I wanted another copy outside Cloud, on storage the client owns, in case the account itself had a problem.

I built [cloud-db-backup](https://github.com/ranium/cloud-db-backup) for this. It's a small Laravel app that runs on Cloud with scale to zero, in the same organisation and region as the client's app. Because it runs on Cloud, it can reach the database with public access turned off, the same way the main app does. The scheduler wakes it at 08:00 UTC. It dumps every database on the cluster, checks that each dump finished, compresses it, and encrypts it with [age](https://age-encryption.org), a small, modern file-encryption tool, before upload. Then it pushes the files to a DigitalOcean Spaces bucket and pings healthchecks.io. Only the private key holders can read a backup, and the bucket never sees plain SQL. The app sleeps for the rest of the day, so it costs close to nothing.

The R2 buckets get the same treatment from a GitHub Action, [cloud-storage-backup-action](https://github.com/ranium/cloud-storage-backup-action), which syncs both production buckets to Spaces every night.

A backup you haven't restored doesn't count, so we ran a restore drill on 12 November. We decrypted a dump, checked its checksum against the manifest, and loaded it into an empty MySQL 8.4. All 42 tables came back.

## Where Cloud fits

Laravel Cloud suits a team that wants to ship a Laravel app without running servers. The app here has billing, queues, scheduled syncs, two environments and a few years of files, and none of it needed more than config changes. Cloud does mean giving up some control. There's no SSH. You get an [interactive console](https://laravel.com/cloud/docs/environments#commands) in the dashboard for things like `php artisan tinker`, and Cloud ships many PHP extensions, with [build add-ons](https://laravel.com/cloud/docs/build-add-ons) such as imagick for more. Outbound requests come from a set of regional IP addresses, not one address of your own. And you plan your data move around a database that's private by default. For this client, that was a fair trade for not patching EC2 servers by hand.

If you're planning the same move, start with the [Laravel Cloud docs](https://laravel.com/cloud/docs), and check the <a href="https://laravel.com/cloud/pricing" rel="sponsored">Laravel Cloud pricing</a> against what you pay for servers and Forge today. Build the environment early, rehearse the data move a day ahead, and copy your files twice.
