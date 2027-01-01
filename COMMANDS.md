# Useful commands

Quick reference. Run everything from the repo root unless a block says otherwise.

<br>

## Everyday development

Build the Rust library (the editor hot-reloads it when its window regains focus):

```sh
cd rust
cargo build
```

Rebuild on every save:

```sh
cd rust
bacon
```

Open the project in the editor:

```sh
godot --path godot -e
```

<br>

## Web build

Build the wasm library and export the game to `out/web/`:

```sh
./build-web.sh
```

Same, then play it at http://localhost:8060:

```sh
./build-web.sh serve
```

Setup and caveats are in README.md, "Web build".

<br>

## Release to GitHub Pages

A pushed tag `v*` builds the web export and deploys it.

1. Commit and push your work first. The tag must point at a commit that has
   `.github/workflows/web.yml`.

   ```sh
   git push origin main
   ```

2. Tag the current commit and push the tag:

   ```sh
   git tag -a v0.1.3 -m "Short description of the release"
   git push origin v0.1.3
   ```

3. Watch the build:

   ```sh
   gh run watch
   ```

   Or open the **Actions** tab: `https://github.com/<user>/<repo>/actions`

4. Play it: `https://<user>.github.io/<repo>/`

<br>

### Tags

| What | Command |
|---|---|
| List tags | `git tag -l` |
| Tag a specific commit | `git tag -a v0.1.3 <commit> -m "..."` |
| See which commit a tag points at | `git show v0.1.3 --stat` |
| Delete a local tag (before pushing) | `git tag -d v0.1.3` |
| Delete a pushed tag | `git push origin :refs/tags/v0.1.3` |

Prefer a new version number over moving a tag that is already pushed.

<br>

### Deploy without a new tag

Rerun the deploy for an existing tag or branch:

```sh
gh workflow run web.yml --ref v0.1.2
```

<br>

### Test the workflow locally (act)

`act` runs the workflow's `build` job on your machine, so you can catch a CI
failure before tagging. It needs a running Docker engine. Only `build` runs
locally: the `deploy` job needs GitHub's own credentials.

```sh
act workflow_dispatch -j build \
  --container-architecture linux/amd64 \
  -P ubuntu-latest=catthehacker/ubuntu:act-latest \
  --artifact-server-path /tmp/act-artifacts
```

- `--container-architecture linux/amd64`: the runner is x86_64. On Apple
  Silicon it runs emulated, so expect it to be several times slower than on
  GitHub.
- `-P ...`: a smaller image that has the tools the workflow uses.
- `--artifact-server-path`: lets the upload step at the end succeed locally.
  The exported game ends up under `/tmp/act-artifacts`.
- List the jobs act sees, without running anything: `act -l`

<br>

### When a deploy fails

| What | Command |
|---|---|
| Recent runs | `gh run list --limit 5` |
| Log of the failed steps | `gh run view <run-id> --log-failed` |
| Rerun only the failed jobs | `gh run rerun <run-id> --failed` |
| Open a run in the browser | `gh run view <run-id> --web` |

<br>

## Git hook

Install the pre-commit hook (once per clone). It runs `cargo fmt --check` and
`cargo clippy` before each commit:

```sh
cd rust
cargo test
```

| What | Command |
|---|---|
| Fix formatting the hook complains about | `cd rust && cargo fmt` |
| Commit once without the hook | `git commit --no-verify` |
| Change the hook | edit `.cargo-husky/hooks/pre-commit`, then `cd rust && cargo test` |

<br>

## Troubleshooting

| Problem | Fix |
|---|---|
| Editor can't load the extension | `cd rust && cargo build` |
| `cargo clean` broke the editor | It deletes the library the editor needs. Run `cargo build` again. |
| Browser: `OnEditor fields not initialized` | Stale converted scenes. `rm -rf godot/.godot/exported`, then `./build-web.sh`. (The script already does this.) |
| Godot error `need 'x86_64'` on Apple Silicon | Godot was started from an Intel shell. Run it with `arch -arm64 godot ...`. (The script already does this.) |
