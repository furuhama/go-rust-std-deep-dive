# Phase 1：エコーサーバを書く

読み物編 第1〜2章に対応するハンズオンです。
仕様と雛形はリポジトリの `phase1-echo-server/` にあります。

## やること

1. Go 版：goroutine per connection + `io.Copy` でエコーサーバを完成させる
2. Rust 版：スレッド per connection + `io::copy` で同じ仕様を完成させる
3. `nc` を2つ開き、同時接続で互いを待たせないことを確認する
4. `notes/phase1-echo-server.md` に比較メモを3〜5行書く

## 考えてほしいこと

- Go の `io.Copy(conn, conn)` はなぜ一行で書けるのか
- Rust で `try_clone()` が必要なのはなぜか。複製されているのは何か
- エラー処理の書き味はどう違うか
- 接続数が1万になったら、それぞれ何が起きるか（第3章）
