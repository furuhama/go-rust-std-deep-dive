# Phase 1：エコーサーバ（両言語・ブロッキング）

同じ仕様を Go と Rust で書き、設計の違いを比べる。

## 仕様

- TCP 127.0.0.1:8080 で待ち受ける
- 接続ごとに、受け取ったバイト列をそのまま返す（エコー）
- 複数クライアントの同時接続に対応する
- クライアントが切断したら、その接続の処理を終了する
- 接続・切断を標準出力にログする

## Go 版（go/）

- net.Listen + goroutine per connection
- エコー本体は io.Copy で書く
- 実行：`cd go && go run .`

## Rust 版（rust/）

- std::net::TcpListener + スレッド per connection
- エコー本体は std::io::copy で書く
- 実行：`cd rust && cargo run`

## 動作確認

```sh
# 別ターミナルで
nc 127.0.0.1 8080
# 文字を打つとそのまま返ってくる
```

同時接続の確認は nc を2つ開いて、片方で打った文字がもう片方を待たせないことを見る。

## 観察ポイント

- なぜ Go はスレッドではなく goroutine で書けるのか。裏で netpoller が何をしているか
- エラー処理の書き味の差（Go の if err != nil vs Rust の ? と Result）
- 接続の所有権：Go は net.Conn をそのまま渡す、Rust は TcpStream の move と clone（try_clone）
- コード量と、書いていて引っかかった場所

## 完了条件

- [ ] Go 版が複数同時接続でエコーを返す
- [ ] Rust 版が複数同時接続でエコーを返す
- [ ] `notes/phase1-echo-server.md` に比較メモを3〜5行書く
