# 開発

Rust は `rust-toolchain.toml` の版を使います。

```sh
cargo run --example gallery
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Linux では GPUI の build に次のライブラリーが要ります（Debian・Ubuntu の名前）。

```sh
sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev
```

macOS では Xcode（Metal のシェーダーを build する）が要ります。Xcode が無いときは、`--features gpui_platform/runtime_shaders` を付けると、シェーダーを起動時にコンパイルします（`cargo package` は窓を開く crate を build しないので、付けません）。

gallery の窓の画像は、`EGPUI_SHOT=<画像>.png`（書き出して終わる）か、`EGPUI_SCRIPT`（押す手順と `shot`）で書き出せます（詳しくは `AGENTS.md`）。画像を撮るだけの `EGPUI_SHOT`、または `shot` の無い `EGPUI_SCRIPT` は、窓を前に出さず、キーボードの入力も取らずに、ほかの窓の後ろに開きます。後ろの窓は macOS が描いた画像を更新しないことがあるので、押してから撮るときは前に出します。

## 版を出す

1. `Cargo.toml` の `version` を上げる PR を、main に入れます
2. main のその commit に、`v<版>` のタグを付けて push します（例: `git tag v0.2.0 origin/main && git push origin v0.2.0`）
3. `.github/workflows/release.yml` が、タグと `Cargo.toml` の版が同じことと、その commit が main にあることを確かめてから、crates.io に上げます

crates.io へは Trusted Publishing で上げるので、リポジトリに crates.io のトークンを置きません。一度上げた版は消せません（yank すると、新しく選ばれなくなるだけです）。

crates.io は、まだ無い crate を Trusted Publishing で上げられません。そこで初めての版だけは、次のようにトークンで上げます。

1. crates.io の Account Settings → API Tokens で、スコープ `publish-new` と `trusted-publishing`、crate `egpui` のトークンを作ります（期限は短くてかまいません）
2. `gh secret set CRATES_IO_TOKEN -R 4rtofl/EGPUI` で、トークンをリポジトリの secret に置きます
3. 上の 2 と 3 のとおりにタグを push します。workflow がトークンで上げ、そのあと自分を crates.io の egpui の Trusted Publisher に登録します
4. `gh secret delete CRATES_IO_TOKEN -R 4rtofl/EGPUI` で secret を消し、crates.io でトークンを取り消します

