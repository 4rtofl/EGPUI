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

macOS では Xcode（Metal のシェーダーを build する）が要ります。Xcode が無いときは、`--features gpui/runtime_shaders` を付けると、シェーダーを起動時にコンパイルします。

## libc と mio を留めている理由

`Cargo.lock` では、libc を 0.2.189 に、mio を 1.2.4 に留めています。

- `gpui` が使う xattr 0.2 は libc の `ENOATTR` を使います。`ENOATTR` は libc 0.2.190 で消えたので、libc が 0.2.190 以上になると、Linux で build できなくなります
- mio 1.2.5 は libc 0.2.190 以上を求めます。mio を上げると、libc も一緒に上がります

`cargo update` のあとは、この 2 つが上がっていないかを確かめてください。EGPUI を使うアプリも、Linux で build するなら同じように留めます。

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

