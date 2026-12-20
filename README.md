# bddkit-s3

A `bddkit` plugin exposing S3-compatible object storage (AWS S3, MinIO, ...) as a `bddkit` resource group named `s3`.

## Building

```bash
cargo build --release
```

The library is written to `target/release/`.

## Installing

`bddkit plugin install s3` installs a release, and `bddkit plugin install` with no name installs every plugin a config with `resources.s3` needs. For a build of your own, point a plugin lock file at the built library, in one of:

- `<directory of the --config file>/.bddkit/plugins.yaml` (project scope, takes precedence)
- `~/.config/bddkit/plugins.yaml` (user scope)

```yaml
# .bddkit/plugins.yaml
plugin:
  - name: s3
    path: ../../bddkit-s3/target/release/libbddkit_s3.so
```

- `name` must equal the plugin's manifest name, `s3`.
- `path` is absolute, or **relative to the lock file's own directory** (`.bddkit/`, not the project root, and not the current working directory).
- **`~` is not expanded** in `path` — a `~/...` path reaches `dlopen` verbatim and fails with a confusing "no such file".

## Configuring an instance

Declare one or more named instances under `resources.s3` in the ordinary `bddkit` config:

```yaml
resources:
  s3:
    main:
      endpoint: http://localhost:9000
      bucket: apibdd-it
      access_key: bddkit-access
      secret_key: bddkit-secret-key
      # optional:
      # region: us-east-1        (default)
      # url_style: path          (default; "virtual-hosted" puts the bucket in a subdomain)
      # fixtures_dir: fixtures   (base directory for `I upload file "<path>" to "<key>"`)
```

| Key | Required | Default |
|---|---|---|
| `endpoint` | yes | — |
| `bucket` | yes | — |
| `access_key` | yes | — |
| `secret_key` | yes | — |
| `region` | no | `us-east-1` |
| `url_style` | no | `path` |
| `fixtures_dir` | no | none: a relative path of the two `I upload file` steps then resolves against the working directory |

**One instance is one bucket.** If your suite touches several buckets, declare several instances and switch between them with `I use "<name>" s3`, the step the host generates for every plugin group, the same way `I use "<name>" api` switches the `api` plugin's resources.

## Checking a configuration

The plugin answers two questions about the block above, beyond the well-formedness check every host runs at startup.

**What keys does this take?** The manifest carries the same table, so the list can be read without opening this file:

```bash
bddkit resource fields s3 --config suite.yaml
```

**Does this configuration reach anything?** The plugin exports a live probe, which a host runs only when asked:

```bash
bddkit doctor --config suite.yaml --live
```

The probe sends one `HEAD` at the bucket root and names what actually failed, because that text is all a report shows:

| What is wrong | What it says |
|---|---|
| nothing answers at `endpoint` | `cannot reach http://…: …` |
| the credentials are refused | `… refused this request for bucket "…": the credentials … were rejected` |
| the bucket is not there | `bucket "…" was not found at http://…` |
| `region` names the wrong one | `… redirected bucket "…" without saying where …` |

The `403` and `404` lines hedge on purpose. AWS answers `404` both for a bucket that is not there and for one these credentials may not see — deliberately, so that a stranger cannot probe for someone else's bucket — and it refuses a bucket-level `HEAD` with `403` when a key carries `s3:GetObject` but not `s3:ListBucket`, which is a key the steps themselves would work with.

The region line comes from a quirk worth knowing: AWS answers a bucket asked for in the wrong region with `301`, carrying the real region in `x-amz-bucket-region` and **no** `Location`. The HTTP client follows redirects, finds nothing to follow, and reports a transport failure, so the probe never sees the status. It recognises the case and names `region` rather than claiming the endpoint is unreachable — which it is not.

The probe times out after five seconds rather than the client default of sixty: an endpoint that drops packets instead of refusing them must not hold `doctor` for two minutes.

It opens a connection, so it is never run during a suite — startup validation stays offline and stays fast, which is what turns a typo in the config into a failure before the first request rather than halfway through the run. The probe creates nothing: a bucket must already exist, as it must for the steps.

## Steps

The plugin provides steps to upload, download, save, delete, count, and list objects; read metadata; create presigned GET/PUT URLs; and assert object content, size, content type, metadata, listings, and access control. `bddkit steps list --config <file> -v` prints every pattern with a description, and `steps_json()` in `src/lib.rs` is the source.

When the run keeps evidence (`bddkit run --events <path> --evidence`, or `--evidence=failures` for failed scenarios only), an assertion that does not hold also shows what it saw, in the console dump and as `evidence` events: an object that is missing shows the request that found nothing and up to 100 keys under the key's own folder, a body that does not match shows the response it was compared with, and a count or a listing that does not match shows up to 100 of the keys it found. Without evidence the plugin sends none of this and makes no extra request; with it, a polled assertion lists the folder again on every attempt. A request that S3 refused shows its exchange either way.

## Failures and their classes

The plugin sends no failure class of its own, so the host's defaults apply:

| What happened | Reply | Class |
|---|---|---|
| An assertion saw a difference or an absence: a missing object, a wrong size, content type, metadata, body, count or listing, or an object that `should not exist` still there | `not_yet` | `assertion` |
| A polled assertion ran out of time | the last attempt's | `assertion` |
| An argument the step cannot use: an unreadable local file, a bad `seconds`, an unknown `read` field or table header, a non-UTF-8 body for a text step, a `with secret` equal to the instance's own | `fatal` | `plugin` |
| The request did not complete (server unreachable, connection reset) | `fatal` | `plugin` |
| S3 answered a status the step does not expect, for example `403` on a `HEAD`, or `404` on `I download` | `fatal` | `plugin` |
| `anonymous access ... should be denied` or `a presigned url ... should be rejected` got an answer that was not `401` or `403` | `fatal` | `plugin` |

A `fatal` is never retried, so an eventual assertion does not wait for a server that is down. The class of a transport failure is therefore `plugin`, not `transport`, and an `anonymous access` finding is `plugin`, not `assertion`. The probe behind `bddkit doctor --live` reports text only and has no class.

## Secrets and per-scenario state

`secret_key` is masked. The host adds the value under any config key with `secret` in its name to its set of secrets, and writes `***` in its place on the console, in both reports and in the event stream, evidence included. A value shorter than the host's `privacy.min_length` (7 by default) is not added. `access_key` is not masked.

The literal in `a presigned url for "<key>" with secret "<secret>" should be rejected` is a secret of the step, but the step does not declare it as one, so the text shows as written. Use a throwaway value there, never the real secret key.

The plugin keeps no state per scenario. What a scenario can leave behind is the host's:

- `I use "<name>" s3` lasts until the end of the scenario. The next scenario starts on the group's default instance again.
- Variables set by `I download`, `I read` and `I presign` live per feature file, so later scenarios of the same file see them.
- A file written by `I save` lives in that feature file's workspace directory, and later scenarios of the file can upload it with `I upload saved file`.
- Objects stay in the bucket. Nothing deletes them at the end of a scenario or a run: use `<<unique()>>` in keys and `I delete all objects under`.

## Examples

`examples/` holds a runnable suite, and `examples/README.md` says how to start it. CI runs the same feature files against Garage.

## Running the tests

Unit tests need no external services:

```bash
cargo test --locked --lib
```

The end-to-end suite needs a `bddkit` binary and an S3 server; `docker-compose.yml` runs [Garage](https://garagehq.deuxfleurs.fr/). The host must speak plugin ABI 4 (bddkit 0.5.0 or newer):

```bash
cargo install --git https://github.com/bddkit/bddkit --tag v0.6.1 --locked bddkit
docker compose up --wait garage
cargo test --locked --test e2e
```

The suite's configs declare an `api` resource, served by the `bddkit-api` plugin: install it (`bddkit plugin install bddkit/bddkit-api`) and set `BDDKIT_API_PLUGIN` to the `libbddkit_api` library it put under the bddkit directory.

The binary is looked for in `$BDDKIT_BIN`, then on `PATH`, then in a sibling `../bddkit` checkout (release before debug) — set `BDDKIT_BIN` to test against a host you built yourself. The three tests that drive the section above through the host skip themselves, saying so, on a host without `bddkit resource fields`.

To run against an S3 you already have instead of the compose file's, point these at it — the unit tests read the same four, and skip the three live probe cases when they are unset:

```bash
export BDDKIT_S3_ENDPOINT=http://127.0.0.1:9000
export BDDKIT_S3_BUCKET=my-test-bucket
export BDDKIT_S3_ACCESS_KEY=…
export BDDKIT_S3_SECRET_KEY=…
```

The bucket must exist, and the suite writes objects into it.

`cargo test` runs the unit tests, and the end-to-end suite when a host is found; that suite then needs the S3 server and `BDDKIT_API_PLUGIN` as above.

## Known limits

1. **No bucket lifecycle steps.** A bucket belongs to a config entry, so a bucket must be created by your infrastructure before the test runs.
2. **`I presign … valid for "0" seconds` is legal** and yields an already-expired URL. A typo of `"0"` for `"60"` therefore fails the *next* step, confusingly, rather than the presign step itself.
3. **A missing metadata key and an empty metadata value are indistinguishable** — both compare equal to `""`.
4. **`I delete all objects under "<prefix>"` lists then deletes**, so it can race a parallel feature file writing into the same prefix. Scope data with `<<unique()>>` or put the files in one `@serial` chain.
5. **Text assertions reject a non-UTF-8 body** rather than comparing replacement characters; use `I save "<key>" as "<name>"` for binary objects.

## Recipes

### A presigned URL expires

Request a presigned URL with the HTTP steps of the `api` plugin (`bddkit plugin install api`, and an `api` resource in the config) and wait for its expiry:

```gherkin
When I presign a "GET" url for "report.pdf" valid for "2" seconds as "url"
And I request "<<url>>" using HTTP GET
And I expect the next assertion to pass within "10" seconds, checking every "500" milliseconds
Then the response code is 403
```

The status of an expired URL is the server's choice: AWS S3 and MinIO answer `403`, Garage answers `400` (`Date is too old`). `examples/features-api/presign.feature` asserts `400` because CI runs Garage.
