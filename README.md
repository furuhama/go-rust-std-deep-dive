# go-rust-std-deep-dive

Go / Rust の標準ライブラリを「読む・再実装する・比べる」ための deep dive ノートと実験場。

同じ問題に対する2つの答えを手で比べることで、各言語の設計思想を言語化していく。

オンライン書籍として育てる。`book/` が mdBook 形式の本文で、読み物編とハンズオン編の2部構成。
章が溜まったら GitHub Pages で公開する。

## なぜ標準ライブラリか

- Go の std はコードが平易で、設計判断がそのまま読める。「設計を読む」楽しさ
- Rust の std は unsafe と不変条件の塊で、借用チェッカに守られない側の世界が見える。「格闘する」楽しさ
- どちらもテストが厚く、自作実装の正しさを検証しやすい

## 現在のテーマ：io / net

io と net は、両言語の設計思想の違いが一番きれいに出るところ。

- Go：io.Reader / io.Writer の合成、goroutine per connection、裏側の netpoller（epoll/kqueue）
- Rust：Read / Write の所有権設計、ブロッキングから mio / epoll イベントループへの降り方

### フェーズ計画

1. **エコーサーバ（両言語・ブロッキング）**
   Go は goroutine per connection + io.Copy、Rust はスレッド per connection + io::copy。
   観察点：なぜ Go はスレッドではなく goroutine で書けるのか。
2. **io の合成を自作する**
   MultiReader / TeeReader / LimitReader 相当を両言語で。
   観察点：インターフェース合成の自由さ vs 型に現れる所有権。
3. **小さな HTTP サーバ**
   TCP ソケットからリクエストをパースし keep-alive まで。
   Go は net/http の実装を読みながら、Rust は手書きパーサで。
4. **Rust でイベントループに降りる**
   mio で epoll ベースのシングルスレッドサーバ。Go の netpoller との対応表を作る。
5. **（任意）非同期の裏側**
   Rust のミニ executor（Future + Waker）自作、Go ランタイムのスケジューラ読み。

参考：『Goならわかるシステムプログラミング』（澁川よしき、ラムダノート）第2〜8章が Phase 1〜3 に対応。

## 今後のテーマ候補

- sync：Mutex / Pool / Map、OS の同期プリミティブとの噛み合い
- context：キャンセル伝播の木構造
- encoding/json：リフレクションと状態機械、速さのための工夫
- Vec / String：再配置とドロップの正確さ（unsafe 入門）
- HashMap（hashbrown）：SwissTable の SIMD 探索
- Rc / Arc：参照カウントと Send/Sync の境界
- ミニ executor：async/await が状態機械に落ちる仕組み

## 進め方のルール

- 1セッション30〜60分。途中で止めても再開できる粒度
- 各テーマは「読む → 書く → 比べる」の順。公式実装を先に読んでから自作する
- 比較メモは `notes/` にテーマごと、3〜5行。長く書かない
- 完成より「違いが言語化できたか」を優先する
