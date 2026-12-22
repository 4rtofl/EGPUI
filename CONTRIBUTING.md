<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Development

Rust is the version in `rust-toolchain.toml`.

```sh
cargo run --example gallery
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
pipx run reuse==6.3.0 lint
```

On Linux, building GPUI needs these libraries (Debian's and Ubuntu's names):

```sh
sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev
```

On macOS, it needs Xcode, which builds the Metal shaders. Without Xcode, add `--features gpui_platform/runtime_shaders`, and the shaders are compiled when the app starts. Leave the feature out of `cargo package`, which does not build the crate that opens windows.

The gallery can write pictures of its window, with `EGPUI_SHOT=<picture>.png` (writes one and quits) or `EGPUI_SCRIPT` (steps that press things, with `shot` among them); `AGENTS.md` has the details. Neither shows the window on the screen or takes the keyboard.

## Language

Everything in the repository is in English: the documents, the docs and comments in the code, and the gallery. Japanese appears only as data, such as the `ja-JP` dates of Candlestick Chart and the strings of a test.

## Copyright and license

Every file states its copyright and license as [REUSE](https://reuse.software/) specifies. The `fmt` job of the CI runs `reuse lint`, which fails when a file does not.

- Add the notice at the top of each new file:

  ```sh
  pipx run reuse==6.3.0 annotate --copyright 4rtofl --year <this year> --license MPL-2.0 <file>
  ```

- A file derived from EasyUI (a component, its gallery page) names EasyUI's author and license too:

  ```sh
  pipx run reuse==6.3.0 annotate --copyright 4rtofl --copyright "Suraj Maurya" --year 2026 --license MPL-2.0 --license MIT <file>
  ```

- A file that cannot hold a comment (a lock file, a picture, a font) goes into `REUSE.toml`.
- What others made (fonts, icons, code taken from a library) keeps its own authors and license. Put the text of a license that is new here into `LICENSES/` with `pipx run reuse==6.3.0 download <SPDX id>`, and add the work to the README's "License".
- Look at the diff after `reuse annotate`: it replaces the first notice it finds, even one in the middle of the file (`src/model_picker.rs` quotes the license of Lobe Icons).
- `reuse` finds a file's encoding with libmagic, which macOS does not have: run `brew install libmagic` first. Its other ways (`reuse[charset-normalizer]`, `reuse[chardet]`) misread some files here and report them as having no notice.

## Releasing a version

1. Merge a pull request that raises `version` in `Cargo.toml` into main.
2. Tag that commit of main `v<version>` and push the tag (for example, `git tag v0.2.0 origin/main && git push origin v0.2.0`).
3. `.github/workflows/release.yml` checks that the tag matches the version in `Cargo.toml` and that the commit is on main, then publishes the crate to crates.io.

The workflow publishes with crates.io's Trusted Publishing, so the repository keeps no crates.io token. A published version cannot be deleted: yanking it only keeps it from being newly picked.

crates.io does not accept a crate it does not have yet through Trusted Publishing, so the very first version goes out with a token:

1. In crates.io's Account Settings → API Tokens, make a token with the scopes `publish-new` and `trusted-publishing` for the crate `egpui`. A short expiry is fine.
2. Put it into the repository's secrets with `gh secret set CRATES_IO_TOKEN -R 4rtofl/EGPUI`.
3. Push the tag as in steps 2 and 3 above. The workflow publishes with the token, then registers itself as the Trusted Publisher of egpui on crates.io.
4. Delete the secret with `gh secret delete CRATES_IO_TOKEN -R 4rtofl/EGPUI`, and revoke the token on crates.io.
