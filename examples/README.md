# Running the examples

Run from the repository root. The suites need a `bddkit` that loads this plugin (see the main README), and an S3 server with the credentials of `docker-compose.yml`:

```bash
docker compose up -d --wait garage
bddkit run --config examples/s3.yaml
bddkit run --config examples/s3-api.yaml
```

`bddkit` looks for a `.bddkit/plugins.yaml` beside the config, then in the user scope. Point one at `target/release/libbddkit_s3.so` (see "Installing" in the main README). `s3-api.yaml` also declares an `api` resource, so its lock file needs the `bddkit-api` plugin too.

| File | What it shows |
|---|---|
| `s3.yaml` | One `s3` instance with the compose file's endpoint, bucket and credentials |
| `features/objects.feature` | Upload with a doc string, `exist`, `contain`, `download` into a variable, counting and clearing a prefix, `not exist`, `save` and `upload saved file`, `equals`, anonymous and foreign-signature access refused. Every key starts with `<<unique()>>` |
| `s3-api.yaml` | The same instance plus an `api` resource on the same endpoint |
| `features-api/presign.feature` | A presigned URL, requested with the `api` plugin's HTTP steps, expiring; asserts `400`, which is what Garage answers (AWS S3 and MinIO answer `403`) |

The files are checked against a real server by `the_shipped_examples_pass_against_a_real_server` in `tests/e2e.rs`.
