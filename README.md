# EGPUI

[EasyUI](https://easyui.site) の部品を [GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作り直した Rust の crate です。EasyUI の色と角丸（`src/styles/tokens.css`）をそのまま使い、React の部品と同じ variant と size を持たせます。

## 使い方

```toml
[dependencies]
egpui = "0.1"
gpui = "0.2.2"
```

gpui は、EGPUI と同じ版を指定してください。版が違うと gpui が 2 つ入り、EGPUI の部品をアプリの画面に置けません。

窓を開く前に、EasyUI の字体（Geist と JetBrains Mono）を `egpui::init` で入れ、Lucide のアイコンを `egpui::Assets` で GPUI に渡します。

```rust
gpui::Application::new().with_assets(egpui::Assets).run(|cx: &mut gpui::App| {
    egpui::init(cx);
    // 窓を開く
});
```

窓の一番外の要素には、browser のページが EasyUI に与えるものを付けます。部品は、字体と行の高さを親から受け継ぎます。`egpui::focus::root` は、Tab と Shift+Tab で部品のボタンや入力欄の間のフォーカスを移し、何も無い所の click でフォーカスを一番外の要素に戻します。一番外の要素は、部品にフォーカスが無いときもキーを受けるために、自分の FocusHandle を持ち、窓を開いたときにフォーカスしておきます。

```rust
use egpui::ActiveTheme;
use gpui::{Styled, relative};

let root = gpui::div()
    .size_full()
    .font_family(cx.theme().font_sans.clone())
    .line_height(relative(1.5));
egpui::focus::root(root, &focus, cx)
```

部品は、GPUI の global に置いた `egpui::Theme` の色で描きます。置いていなければ、EasyUI の暗い色（`Theme::dark()`）を使います。明るい色にするときや、アプリの色に合わせるときは、`Theme` を置きます。

```rust
cx.set_global(egpui::Theme::light());
```

部品を入れる要素には、幅を決めておきます（`.flex_col()` の中のスクロールする `div` なら `.w_full()`）。GPUI の配置（taffy 0.9）は、幅をまだ決めていない flex の要素の子を、`max_w` で狭める前の広い幅で並べ、そのとき測った高さを使い続けます。`max_w` の付いた部品（EasyUI の Login のカードは `max-w-md`）は、折り返した文が切れたり重なったりします。

```rust
use egpui::{Button, ButtonVariant};

Button::new("save")
    .label("保存する")
    .variant(ButtonVariant::Secondary)
    .on_click(|_, _, _| println!("saved"))
```

## 部品

EasyUI の部品ごとに、同じ名前のモジュールがあります（Smooth Accordion は `egpui::smooth_accordion`）。主な型は crate の直下にもあります（`egpui::SmoothAccordion`）。EasyUI と違うところは、各モジュールの doc の「EasyUI との違い」に書いてあります。GPUI の要素は回転・拡大縮小・ぼかし・字間を持たないので、それを使う部品は `canvas` で描くか、近い動きで代えています。

文の長さは easyui.site より 2〜3% 長くなります。easyui.site は `body` と `p` に `letter-spacing: -0.011em`（`--tracking-body`）を付けていて、16px の body では -0.176px になり、中の字はこの px をそのまま受け継ぎます（`h1`・`h2`・`h3` は -0.035em・-0.028em・-0.02em）。EGPUI の部品はこの字間を付けていません。14px の Geist の「Forever」は、easyui.site で 46.91px、EGPUI で 48.13px です。部品が指定する `tracking-*` は、`egpui::text::TrackedText` で描きます。

`cargo run --example gallery` で、すべての部品を、easyui.site の部品のページと同じ見本で見られます。ページを指定して開くときは `cargo run --example gallery -- <gallery のページ>` です。

<!-- components:start -->
| EasyUI の部品 | モジュール | gallery のページ |
|---|---|---|
| [Activity Feed](https://easyui.site/components/activity-feed) | `egpui::activity_feed` | `activity-feed` |
| [Activity Heatmap](https://easyui.site/components/activity-heatmap) | `egpui::activity_heatmap` | `activity-heatmap` |
| [Advanced Data Table](https://easyui.site/components/advanced-data-table) | `egpui::advanced_data_table` | `advanced-data-table` |
| [AI Agent Activity](https://easyui.site/components/ai-agent-activity) | `egpui::ai_agent_activity` | `ai-agent-activity` |
| [AI Image Reveal](https://easyui.site/components/ai-image-reveal) | `egpui::ai_image_reveal` | `ai-image-reveal` |
| [AI Response](https://easyui.site/components/ai-response) | `egpui::ai_response` | `ai-response` |
| [Airport Matrix Clock](https://easyui.site/components/airport-matrix-clock) | `egpui::airport_matrix_clock` | `airport-matrix-clock` |
| [Alert](https://easyui.site/components/alert) | `egpui::alert` | `alert` |
| [Animated File Upload](https://easyui.site/components/animated-file-upload) | `egpui::animated_file_upload` | `animated-file-upload` |
| [Animated Number Morph](https://easyui.site/components/animated-number) | `egpui::animated_number` | `animated-number` |
| [Animated Tabs](https://easyui.site/components/animated-tabs) | `egpui::animated_tabs` | `animated-tabs` |
| [Avatar Stack](https://easyui.site/components/avatar-stack) | `egpui::avatar_stack` | `avatar-stack` |
| [Badge](https://easyui.site/components/badge) | `egpui::badge` | `badge` |
| [Bar Chart](https://easyui.site/components/bar-chart) | `egpui::bar_chart` | `bar-chart` |
| [Batch Gesture Tray](https://easyui.site/components/batch-gesture-tray) | `egpui::batch_gesture_tray` | `batch-gesture-tray` |
| [Book Call Button](https://easyui.site/components/book-call-button) | `egpui::book_call_button` | `book-call-button` |
| [Bookshelf](https://easyui.site/components/bookshelf) | `egpui::bookshelf` | `bookshelf` |
| [Branching Submenu](https://easyui.site/components/branching-submenu) | `egpui::branching_submenu` | `branching-submenu` |
| [Breadcrumb](https://easyui.site/components/breadcrumb) | `egpui::breadcrumb` | `breadcrumb` |
| [Butterfly](https://easyui.site/components/butterfly) | `egpui::butterfly` | `butterfly` |
| [Button](https://easyui.site/components/button) | `egpui::button` | `button` |
| [Calendar](https://easyui.site/components/calendar) | `egpui::calendar` | `calendar` |
| [Candlestick Chart](https://easyui.site/components/candlestick-chart) | `egpui::candlestick_chart` | `candlestick-chart` |
| [Car Smoke Page Transition](https://easyui.site/components/car-smoke-page-transition) | `egpui::car_smoke_page_transition` | `car-smoke-page-transition` |
| [Chat](https://easyui.site/components/chat) | `egpui::chat` | `chat` |
| [Circular Orbit](https://easyui.site/components/circular-orbit) | `egpui::circular_orbit` | `circular-orbit` |
| [Code Snippet Deck](https://easyui.site/components/code-snippet-deck) | `egpui::code_snippet_deck` | `code-snippet-deck` |
| [Combobox](https://easyui.site/components/combobox) | `egpui::combobox` | `combobox` |
| [Command Menu](https://easyui.site/components/command-menu) | `egpui::command_menu` | `command-menu` |
| [Cursor Follower](https://easyui.site/components/cursor-follower) | `egpui::cursor_follower` | `cursor-follower` |
| [Data Table](https://easyui.site/components/data-table) | `egpui::data_table` | `data-table` |
| [Date Picker](https://easyui.site/components/date-picker) | `egpui::date_picker` | `date-picker` |
| [Density Lens](https://easyui.site/components/density-lens) | `egpui::density_lens` | `density-lens` |
| [Dependency Trace](https://easyui.site/components/dependency-trace) | `egpui::dependency_trace` | `dependency-trace` |
| [Depth Corridor](https://easyui.site/components/depth-corridor) | `egpui::depth_corridor` | `depth-corridor` |
| [DirectionalTooltip](https://easyui.site/components/directional-tooltip) | `egpui::directional_tooltip` | `directional-tooltip` |
| [Donut Chart](https://easyui.site/components/donut-chart) | `egpui::donut_chart` | `donut-chart` |
| [Dot Field](https://easyui.site/components/dot-field) | `egpui::dot_field` | `dot-field` |
| [Dot Shader](https://easyui.site/components/dot-shader) | `egpui::dot_shader` | `dot-shader` |
| [Drag to Confirm](https://easyui.site/components/drag-to-confirm) | `egpui::drag_to_confirm` | `drag-to-confirm` |
| [DrawCheckbox](https://easyui.site/components/draw-checkbox) | `egpui::draw_checkbox` | `draw-checkbox` |
| [Dynamic Island](https://easyui.site/components/dynamic-island) | `egpui::dynamic_island` | `dynamic-island` |
| [Earnings](https://easyui.site/components/earnings) | `egpui::earnings` | `earnings` |
| [Evil Eye](https://easyui.site/components/evil-eye) | `egpui::evil_eye` | `evil-eye` |
| [Expandable Data Row](https://easyui.site/components/expandable-data-row) | `egpui::expandable_data_row` | `expandable-data-row` |
| [Expandable Search](https://easyui.site/components/expandable-search) | `egpui::expandable_search` | `expandable-search` |
| [FAQ](https://easyui.site/components/faq) | `egpui::faq` | `faq` |
| [Floating Action Dock](https://easyui.site/components/floating-action-dock) | `egpui::floating_action_dock` | `floating-action-dock` |
| [Focus Mode](https://easyui.site/components/focus-mode) | `egpui::focus_mode` | `focus-mode` |
| [Form](https://easyui.site/components/form) | `egpui::form` | `form` |
| [Funnel Chart](https://easyui.site/components/funnel-chart) | `egpui::funnel_chart` | `funnel-chart` |
| [Glass Navbar](https://easyui.site/components/glass-navbar) | `egpui::glass_navbar` | `glass-navbar` |
| [Glitch Text](https://easyui.site/components/glitch-text) | `egpui::glitch_text` | `glitch-text` |
| [Glyph Matrix](https://easyui.site/components/glyph-matrix) | `egpui::glyph_matrix` | `glyph-matrix` |
| [Gooey Menu](https://easyui.site/components/gooey-menu) | `egpui::gooey_menu` | `gooey-menu` |
| [Gravity Particle Burst](https://easyui.site/components/gravity-particle-burst) | `egpui::gravity_particle_burst` | `gravity-particle-burst` |
| [Hamburger Menu](https://easyui.site/components/hamburger-menu) | `egpui::hamburger_menu` | `hamburger-menu` |
| [Interactive Area Chart](https://easyui.site/components/interactive-area-chart) | `egpui::interactive_area_chart` | `interactive-area-chart` |
| [Interactive Timeline](https://easyui.site/components/interactive-timeline) | `egpui::interactive_timeline` | `interactive-timeline` |
| [Intro Loader](https://easyui.site/components/intro-loader) | `egpui::intro_loader` | `intro-loader` |
| [iOS-style Search Bar](https://easyui.site/components/ios-search-bar) | `egpui::ios_search_bar` | `ios-search-bar` |
| [Liquid Ripple Button](https://easyui.site/components/liquid-ripple-button) | `egpui::liquid_ripple_button` | `liquid-ripple-button` |
| [Liquid Toggle](https://easyui.site/components/liquid-toggle) | `egpui::liquid_toggle` | `liquid-toggle` |
| [Live Line Chart](https://easyui.site/components/live-line-chart) | `egpui::live_line_chart` | `live-line-chart` |
| [Loader](https://easyui.site/components/loader) | `egpui::loader` | `loader` |
| [LockInput](https://easyui.site/components/lock-input) | `egpui::lock_input` | `lock-input` |
| [Login](https://easyui.site/components/login) | `egpui::login` | `login` |
| [macOS Folder Cards](https://easyui.site/components/mac-os-folder-cards) | `egpui::mac_os_folder_cards` | `mac-os-folder-cards` |
| [Magnetic Button](https://easyui.site/components/magnetic-button) | `egpui::magnetic_button` | `magnetic-button` |
| [Meteors](https://easyui.site/components/meteors) | `egpui::meteors` | `meteors` |
| [Metric HUD](https://easyui.site/components/metric-hud) | `egpui::metric_hud` | `metric-hud` |
| [Model Picker](https://easyui.site/components/model-picker) | `egpui::model_picker` | `model-picker` |
| [Money Card](https://easyui.site/components/money-card) | `egpui::money_card` | `money-card` |
| [Morphing Blob](https://easyui.site/components/morphing-blob) | `egpui::morphing_blob` | `morphing-blob` |
| [Morphing Button](https://easyui.site/components/morphing-button) | `egpui::morphing_button` | `morphing-button` |
| [Morphing Dialog](https://easyui.site/components/morphing-dialog) | `egpui::morphing_dialog` | `morphing-dialog` |
| [Morphing Icon](https://easyui.site/components/morphing-icon) | `egpui::morphing_icon` | `morphing-icon` |
| [Morphing Mega Menu](https://easyui.site/components/morphing-mega-menu) | `egpui::morphing_mega_menu` | `morphing-mega-menu` |
| [Morphing Shape Loader](https://easyui.site/components/morphing-shape-loader) | `egpui::morphing_shape_loader` | `morphing-shape-loader` |
| [Neon Edge Button](https://easyui.site/components/neon-edge-button) | `egpui::neon_edge_button` | `neon-edge-button` |
| [Nimbu Mirchi](https://easyui.site/components/nimbu-mirchi) | `egpui::nimbu_mirchi` | `nimbu-mirchi` |
| [Not Found](https://easyui.site/components/not-found) | `egpui::not_found` | `not-found` |
| [Notification Bell](https://easyui.site/components/notification-bell) | `egpui::notification_bell` | `notification-bell` |
| [Notification Stack](https://easyui.site/components/notification-stack) | `egpui::notification_stack` | `notification-stack` |
| [Orbital Loading Ring](https://easyui.site/components/orbital-loading-ring) | `egpui::orbital_loading_ring` | `orbital-loading-ring` |
| [OriginDropdown](https://easyui.site/components/origin-dropdown) | `egpui::origin_dropdown` | `origin-dropdown` |
| [OTP Input](https://easyui.site/components/otp-input) | `egpui::otp_input` | `otp-input` |
| [Package Box](https://easyui.site/components/package-box) | `egpui::package_box` | `package-box` |
| [Particle Delete](https://easyui.site/components/particle-delete) | `egpui::particle_delete` | `particle-delete` |
| [Payment Receipt Printer](https://easyui.site/components/payment-receipt-printer) | `egpui::payment_receipt_printer` | `payment-receipt-printer` |
| [Payment Status](https://easyui.site/components/payment-status) | `egpui::payment_status` | `payment-status` |
| [Peek Card](https://easyui.site/components/peek-card) | `egpui::peek_card` | `peek-card` |
| [Photo Box](https://easyui.site/components/photo-box) | `egpui::photo_box` | `photo-box` |
| [Pill Navigation](https://easyui.site/components/pill-navigation) | `egpui::pill_navigation` | `pill-navigation` |
| [PressButton](https://easyui.site/components/press-button) | `egpui::press_button` | `press-button` |
| [Pricing](https://easyui.site/components/pricing) | `egpui::pricing` | `pricing` |
| [Product Tour](https://easyui.site/components/product-tour) | `egpui::product_tour` | `product-tour` |
| [Profile Card](https://easyui.site/components/profile-card) | `egpui::profile_card` | `profile-card` |
| [Prompt Input](https://easyui.site/components/prompt-input) | `egpui::prompt_input` | `prompt-input` |
| [Pull to Refresh](https://easyui.site/components/pull-to-refresh) | `egpui::pull_to_refresh` | `pull-to-refresh` |
| [Rainbow Button](https://easyui.site/components/rainbow-button) | `egpui::rainbow_button` | `rainbow-button` |
| [Recovery Ledger](https://easyui.site/components/recovery-ledger) | `egpui::recovery_ledger` | `recovery-ledger` |
| [Reveal Card](https://easyui.site/components/reveal-card) | `egpui::reveal_card` | `reveal-card` |
| [Rocket Party Popper](https://easyui.site/components/rocket-party-popper) | `egpui::rocket_party_popper` | `rocket-party-popper` |
| [Schedule Planner](https://easyui.site/components/schedule-planner) | `egpui::schedule_planner` | `schedule-planner` |
| [Scroll Progress Navigation](https://easyui.site/components/scroll-progress-nav) | `egpui::scroll_progress_nav` | `scroll-progress-nav` |
| [Scroll Velocity Text](https://easyui.site/components/scrollvelocitytext) | `egpui::scrollvelocitytext` | `scrollvelocitytext` |
| [Selection Basket](https://easyui.site/components/selection-basket) | `egpui::selection_basket` | `selection-basket` |
| [SettleModal](https://easyui.site/components/settle-modal) | `egpui::settle_modal` | `settle-modal` |
| [Sheet](https://easyui.site/components/sheet) | `egpui::sheet` | `sheet` |
| [Shooting Stars](https://easyui.site/components/shooting-stars) | `egpui::shooting_stars` | `shooting-stars` |
| [Sidebar](https://easyui.site/components/sidebar) | `egpui::sidebar` | `sidebar` |
| [Sign Up](https://easyui.site/components/sign-up) | `egpui::sign_up` | `sign-up` |
| [Skeleton](https://easyui.site/components/skeleton) | `egpui::skeleton` | `skeleton` |
| [SlidePagination](https://easyui.site/components/slide-pagination) | `egpui::slide_pagination` | `slide-pagination` |
| [Small Floating Dock](https://easyui.site/components/small-floating-dock) | `egpui::small_floating_dock` | `small-floating-dock` |
| [Smart Comparison](https://easyui.site/components/smart-comparison) | `egpui::smart_comparison` | `smart-comparison` |
| [Smooth Accordion](https://easyui.site/components/smooth-accordion) | `egpui::smooth_accordion` | `smooth-accordion` |
| [Sparkles Core](https://easyui.site/components/sparkles-core) | `egpui::sparkles_core` | `sparkles-core` |
| [Speed Warp](https://easyui.site/components/speed-warp) | `egpui::speed_warp` | `speed-warp` |
| [Split Button](https://easyui.site/components/split-button) | `egpui::split_button` | `split-button` |
| [Spotlight Card](https://easyui.site/components/spotlight-card) | `egpui::spotlight_card` | `spotlight-card` |
| [Spotlight Search](https://easyui.site/components/spotlight-search) | `egpui::spotlight_search` | `spotlight-search` |
| [SpringSelect](https://easyui.site/components/spring-select) | `egpui::spring_select` | `spring-select` |
| [Stack Unfold Panel](https://easyui.site/components/stack-unfold-panel) | `egpui::stack_unfold_panel` | `stack-unfold-panel` |
| [Stacked Cards](https://easyui.site/components/stacked-cards) | `egpui::stacked_cards` | `stacked-cards` |
| [Stat Card](https://easyui.site/components/stat-card) | `egpui::stat_card` | `stat-card` |
| [Stepper](https://easyui.site/components/stepper) | `egpui::stepper` | `stepper` |
| [Sticky Pages](https://easyui.site/components/sticky-pages) | `egpui::sticky_pages` | `sticky-pages` |
| [Story Cards](https://easyui.site/components/story-card) | `egpui::story_card` | `story-card` |
| [StretchSwitch](https://easyui.site/components/stretch-switch) | `egpui::stretch_switch` | `stretch-switch` |
| [Text Scramble Decoder](https://easyui.site/components/text-scramble-decoder) | `egpui::text_scramble_decoder` | `text-scramble-decoder` |
| [Thinking Orb](https://easyui.site/components/thinking-orb) | `egpui::thinking_orb` | `thinking-orb` |
| [Torque Dial](https://easyui.site/components/torque-dial) | `egpui::torque_dial` | `torque-dial` |
| [Traffic Card](https://easyui.site/components/traffic-card) | `egpui::traffic_card` | `traffic-card` |
| [Typewriter Button](https://easyui.site/components/typewriter-button) | `egpui::typewriter_button` | `typewriter-button` |
| [Undo Toast](https://easyui.site/components/undo-toast) | `egpui::undo_toast` | `undo-toast` |
| [UnfoldAccordion](https://easyui.site/components/unfold-accordion) | `egpui::unfold_accordion` | `unfold-accordion` |
| [VelocityToast](https://easyui.site/components/velocity-toast) | `egpui::velocity_toast` | `velocity-toast` |
| [Wallet Balance](https://easyui.site/components/wallet-balance) | `egpui::wallet_balance` | `wallet-balance` |
| [Wallet Card](https://easyui.site/components/wallet-card) | `egpui::wallet_card` | `wallet-card` |
| [Wave Transition](https://easyui.site/components/wave-transition) | `egpui::wave_transition` | `wave-transition` |
<!-- components:end -->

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

### 版を出す

1. `Cargo.toml` の `version` を上げる PR を、main に入れます
2. main のその commit に、`v<版>` のタグを付けて push します（例: `git tag v0.2.0 origin/main && git push origin v0.2.0`）
3. `.github/workflows/release.yml` が、タグと `Cargo.toml` の版が同じことと、その commit が main にあることを確かめてから、crates.io に上げます

crates.io へは Trusted Publishing で上げるので、リポジトリに crates.io のトークンを置きません。一度上げた版は消せません（yank すると、新しく選ばれなくなるだけです）。

crates.io は、まだ無い crate を Trusted Publishing で上げられません。そこで初めての版だけは、次のようにトークンで上げます。

1. crates.io の Account Settings → API Tokens で、スコープ `publish-new` と `trusted-publishing`、crate `egpui` のトークンを作ります（期限は短くてかまいません）
2. `gh secret set CRATES_IO_TOKEN -R 4rtofl/EGPUI` で、トークンをリポジトリの secret に置きます
3. 上の 2 と 3 のとおりにタグを push します。workflow がトークンで上げ、そのあと自分を crates.io の egpui の Trusted Publisher に登録します
4. `gh secret delete CRATES_IO_TOKEN -R 4rtofl/EGPUI` で secret を消し、crates.io でトークンを取り消します

## ライセンス

[MPL-2.0](LICENSE) です。部品の形は EasyUI（MIT、© 2026 Suraj Maurya）から取っています。EasyUI のライセンス文は [LICENSE-EASYUI](LICENSE-EASYUI) にあります。
