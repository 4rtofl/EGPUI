# EGPUI

[EasyUI](https://easyui.site) の部品を [GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作り直した Rust の crate です。EasyUI の色と角丸（`src/styles/tokens.css`）をそのまま使い、React の部品と同じ variant と size を持たせます。

## 使い方

```toml
[dependencies]
egpui = "0.1"
gpui = "0.2.2"
```

gpui は、EGPUI と同じ版を指定してください。版が違うと gpui が 2 つ入り、EGPUI の部品をアプリの画面に置けません。

```rust
use egpui::{Button, ButtonVariant};

Button::new("save")
    .label("保存する")
    .variant(ButtonVariant::Secondary)
    .on_click(|_, _, _| println!("saved"))
```

部品は、GPUI の global に置いた `egpui::Theme` の色で描きます。置いていなければ、EasyUI の暗い色（`Theme::dark()`）を使います。明るい色にするときや、アプリの色に合わせるときは、`Theme` を置きます。

```rust
cx.set_global(egpui::Theme::light());
```

## 部品

| 部品 | EasyUI | できること |
|---|---|---|
| `Button` | [Button](https://easyui.site/components/button) | variant（Primary・Secondary・Outline・Ghost・Destructive・Success・Link）、size（Sm・Md・Lg・Icon）、disabled、full_width、前後のアイコン |

すべての部品は `cargo run --example gallery` で見られます。

## 開発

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

### libc と mio を留めている理由

`Cargo.lock` では、libc を 0.2.189 に、mio を 1.2.4 に留めています。

- `gpui` が使う xattr 0.2 は libc の `ENOATTR` を使います。`ENOATTR` は libc 0.2.190 で消えたので、libc が 0.2.190 以上になると、Linux で build できなくなります
- mio 1.2.5 は libc 0.2.190 以上を求めます。mio を上げると、libc も一緒に上がります

`cargo update` のあとは、この 2 つが上がっていないかを確かめてください。EGPUI を使うアプリも、Linux で build するなら同じように留めます。

## ライセンス

[MPL-2.0](LICENSE) です。部品の形は EasyUI（MIT、© 2026 Suraj Maurya）から取っています。EasyUI のライセンス文は [LICENSE-EASYUI](LICENSE-EASYUI) にあります。
