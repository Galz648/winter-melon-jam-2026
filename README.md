# Godot + Rust game jam template

Starting point for a Godot 4 jam game with logic in Rust (godot-rust / gdext),
following the [godot-rust book's Hello World setup](https://godot-rust.github.io/book/intro/hello-world.html).
It comes with a web export, a GitHub Pages deploy on every tag, and a
pre-commit hook. There is no game in it: one Rust node and one scene.

<br>

## Start a jam from this template

1. On GitHub: **Use this template > Create a new repository**.
2. Clone it, then build once:

   ```sh
   cd rust
   cargo build
   cargo test    # installs the pre-commit hook
   ```

3. Set the game title: `config/name` in `godot/project.godot`.
4. Enable GitHub Pages once. See "Deploy: useful commands" below.
5. Push a tag to check the deploy works before the jam starts.

<br>

## Deploy: useful commands

Every pushed tag `v*` builds the web export and deploys it to GitHub Pages
(`.github/workflows/web.yml`). The game is served at
`https://<user>.github.io/<repo>/`. More commands (tags, local CI runs with
`act`) are in `COMMANDS.md`.

<br>

### Set up Pages (once per repo)

A repo made from this template does not inherit the Pages setting. Turn it on
before the first tag, in one of two ways:

- Web: **Settings > Pages > Build and deployment > Source: GitHub Actions**.
- CLI, from inside the clone (`gh` fills in `{owner}/{repo}` from the remote):

  ```sh
  gh api -X POST repos/{owner}/{repo}/pages -f build_type=workflow
  ```

Check it worked:

```sh
gh api repos/{owner}/{repo}/pages --jq '.build_type, .html_url'
```

This prints `workflow` and the game's URL.

Notes:

- The workflow cannot turn Pages on by itself: the default `GITHUB_TOKEN` has
  no admin rights.
- Pages on a private repo needs a paid GitHub plan.

<br>

### Deploy

```sh
git push origin main                     # the tag must point at a pushed commit
git tag -a v0.1.0 -m "Short description"
git push origin v0.1.0
gh run watch                             # follow the build
```

Prefer a new version number over moving a tag that is already pushed.

<br>

### Redeploy or debug

| What | Command |
|---|---|
| Redeploy an existing tag | `gh workflow run web.yml --ref v0.1.0` |
| Recent runs | `gh run list --limit 5` |
| Log of the failed steps | `gh run view <run-id> --log-failed` |
| Rerun only the failed jobs | `gh run rerun <run-id> --failed` |
| Open the deployed game | `gh api repos/{owner}/{repo}/pages --jq .html_url` |

If `build` passes but `deploy` fails, Pages is probably not enabled yet. Turn
it on (above), then redeploy the tag.

<br>

## How development works

This section is the day-to-day loop: who does what, how a change reaches the
editor, and how to work on it with other people.

<br>

### The split: Rust for logic, the editor for everything else

Game logic lives in Rust classes, in `rust/src/`. Each class extends a Godot
node (`Sprite2D`, `CharacterBody2D`, `HBoxContainer`, and so on) and shows up
in the editor's **Create Node** list like a built-in node.

Everything visual is done in the Godot editor: scenes, sprites, tilemaps,
levels, UI layout, animations. No code is needed for that.

The two sides meet in three places:

- **Exported properties** (`#[export]`). A field marked this way appears in
  the editor's Inspector, so anyone can tune it (a speed, a texture, a starting
  value) without touching Rust.
- **Signals** (`#[signal]`). Rust announces that something happened
  (`hunger_changed`, `died`), and other nodes are connected to it in the
  editor's Node tab.
- **Nodes placed in scenes**. Rust code finds the nodes a designer placed,
  for example `Marker2D` spawn points in a level.

<br>

### The loop

1. Edit a Rust file in `rust/src/`.
2. Build:

   ```sh
   cd rust
   cargo build
   ```

3. Switch back to the Godot editor window.

   The editor reloads the library when its window regains focus, with no
   restart. This works because `reloadable = true` is set in the
   `.gdextension` file.

4. Run the game from the editor (F5), or check the change in the Inspector.

Hot reload was tested with changed default values and newly added methods.
If you remove or retype an exported property or change a signal, restart the
editor to be safe.

<br>

### Local API docs

Build the godot-rust API docs for the exact version this project uses
(gdext `=0.5.5`) and open them in the browser:

```sh
cd rust
cargo docs
```

`cargo docs` is an alias in `rust/.cargo/config.toml` for
`cargo doc -p godot --no-deps --open`.

- Works offline, and matches the pinned version. Online, the same version is
  at https://docs.rs/godot/0.5.5/godot/; https://godot-rust.github.io/docs/gdext/
  follows the latest code, which may not match.
- The first run takes about 30 seconds. The pages go to
  `rust/target/doc/godot/index.html`; open that file directly next time.
- Every Godot class is under `godot::classes` (for example
  `godot::classes::Node2D`). Use the search bar at the top.

<br>

### Working with others

**Programmers** need Rust installed, and run `cargo build` once after every
clone or pull that touches `rust/`. Godot cannot open the project's Rust nodes
until the library exists in `rust/target/`.

**Artists and designers** who don't have Rust need the built library some
other way: a teammate sends it, or it is built by CI. Agree on this before you
start. Without it, the editor shows an import error for the extension.

**Git habits** that avoid conflicts:

- **One scene, one owner at a time.** `.tscn` files merge badly. Two people
  editing different properties usually merges cleanly; two people adding nodes
  to the same scene conflicts.
- **Commit a scene once from the editor** before others start editing it.
  Godot rewrites a hand-written scene on its first save (it adds an id to
  every node), and two people's first saves produce different ids.
- **Commit `Cargo.lock`**, so everyone builds the same dependency versions.
- **Keep `cargo build` green before every commit.**
- **Git hook:** run `cargo test` once after cloning. It installs a pre-commit
  hook (from `.cargo-husky/hooks/`, via the `cargo-husky` dev-dependency) that
  runs `cargo fmt --check` and `cargo clippy`. Skip once with
  `git commit --no-verify`.

<br>

### Platforms

| Platform | Notes |
|---|---|
| macOS (Intel and Apple Silicon) | Works as is. |
| Windows x86_64 | Works as is. |
| Linux x86_64, glibc | Works as is, with the official Godot build. |
| Linux, musl (e.g. Void musl) | Use the distro's Godot package (the official build needs glibc), and build with `RUSTFLAGS="-C target-feature=-crt-static" cargo build`. |
| Linux ARM | Not set up. Add `linux.debug.arm64` / `linux.release.arm64` lines to the `.gdextension` file. |
| Web | Works, single-threaded. See "Web build" below. |

<br>

---

<br>

## Project layout

```
.
├── godot/                     Godot project (open this folder in the editor)
│   ├── project.godot
│   ├── main.tscn              Main scene: the Rust Main node and a Label
│   ├── export_presets.cfg     Web export preset
│   └── game.gdextension       Tells Godot where the Rust library is
├── build-web.sh               Web build (local and CI)
├── .github/workflows/web.yml  Deploy to GitHub Pages on tag v*
└── rust/                      Rust crate, compiled to a dynamic library
    ├── Cargo.toml
    └── src/
        ├── lib.rs             GDExtension entry point
        └── main_scene.rs      Example node: replace with your game
```

<br>

## First run

```sh
cd rust
cargo build          # produces rust/target/debug/libgame.{dylib,so} / game.dll
```

Then open `godot/project.godot` in Godot 4.1 or newer. The project was last
saved with Godot 4.7, so an older version shows a warning on open.

Add your Rust classes in `rust/src/` (for example the `Player` class from the
book), and register each new file as a module in `lib.rs`.

<br>

## Using a different project name

The name `game` is the Rust crate name. It sets the compiled library's
filename, and Godot loads the library by that filename.

If you rename it, the following must match:

1. **`rust/Cargo.toml`**: change `name = "game"` under `[package]`.

2. **`godot/game.gdextension`**: in `[libraries]`, replace `game`
   in every path (10 lines) with the new name.

   Write it as it appears in the filename: `lib<name>.so`, `lib<name>.dylib`,
   `<name>.dll`. A hyphen in the crate name becomes an underscore in the
   filename (`my-game` gives `libmy_game.dylib`).

3. Run `cargo build` again, then reopen the project in Godot.

<br>

Optional renames:

- **Game title**: `config/name` in `godot/project.godot`. Display only.

- **The `rust/` folder**: if you rename it, change the `res://../rust/` prefix
  in every `.gdextension` path.

- **The `.gdextension` file**: any name works. Delete
  `godot/.godot/extension_list.cfg` afterwards so the editor rebuilds it with
  the new filename.

- **`MyExtension` in `lib.rs`**: any name works. Leave
  `entry_symbol = "gdext_rust_init"` as it is.

<br>

## Web build

`./build-web.sh` builds the Rust library for wasm and exports the game to
`out/web/`. `./build-web.sh serve` also serves it on http://localhost:8060.

One-time setup:

- `rustup toolchain install nightly`, then
  `rustup +nightly component add rust-src` and
  `rustup +nightly target add wasm32-unknown-emscripten`.
- emsdk 4.0.11 (`./emsdk install 4.0.11 && ./emsdk activate 4.0.11`). The
  script looks in `~/emsdk`; set `EMSDK_DIR` to override.
  emsdk 3.1.74 gives a `__cpp_exception` LinkError in the browser.
- LLVM for bindgen (`brew install llvm`); override with `LIBCLANG_PATH` /
  `LLVM_PATH`.
- Godot 4.7.2 web export templates (Editor > Manage Export Templates). The
  Web preset picks `web_dlink_nothreads_release.zip` itself, so no paths are
  machine-specific.

Things that matter:

- **gdext is pinned to `=0.5.5`.** 0.5.6 fails to compile for wasm32
  (`RustVariant` size assertion). Try a newer release before unpinning.
- The web build uses the `web` cargo profile (`panic = "abort"`): a Rust
  panic in the browser aborts the game with little output. Native builds keep
  normal panics.
- Single-threaded, so any static host works (itch.io, GitHub Pages); no
  COOP/COEP headers needed.
- Hot reload is desktop-only. On the web every change is rebuild + export +
  page reload.
- **GitHub Pages:** pushing a tag `v*` builds and deploys the game
  (`.github/workflows/web.yml`). Enable once: Settings > Pages > Source:
  GitHub Actions.

<br>

## Troubleshooting

If Godot can't load the extension, check that:

- `cargo build` succeeded.

- `crate-type = ["cdylib"]` is in `Cargo.toml`.

- The paths in the `.gdextension` file match the actual file in
  `rust/target/debug/`.

- On musl Linux, the library was built with `-crt-static` turned off (see
  Platforms).
