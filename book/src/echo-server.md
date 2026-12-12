# 2. エコーサーバ、2つの答え

TCP エコーサーバは、受け取ったバイト列をそのまま返すだけのプログラムです。
単純ですが、並行処理モデルと io 抽象化の違いが凝縮されています。

## Go の答え：goroutine per connection

```go
for {
    conn, err := ln.Accept()
    if err != nil {
        continue
    }
    go handleConn(conn)
}

func handleConn(conn net.Conn) {
    defer conn.Close()
    io.Copy(conn, conn)
}
```

接続ごとに goroutine を1つ起動し、`io.Copy(conn, conn)` で読みながら書く。
`net.Conn` は Reader と Writer の両方を満たすので、同じ値を両方に渡せます。

ここで起きていることを考えてみましょう。`io.Copy` は内部で `Read` を呼び、
データが来るまでブロックします。goroutine がブロックしている間、
OS スレッドはどうなっているのか。実は Go ランタイムが裏で
epoll（Linux）や kqueue（macOS）を使い、データが来た接続の goroutine だけを
起こしています。これが netpoller です。表からは「ブロッキングに書いたコード」が、
裏ではイベント駆動で動いています。第3章で詳しく見ます。

## Rust の答え：スレッド per connection

```rust
for stream in listener.incoming() {
    let stream = stream?;
    thread::spawn(move || handle_conn(stream));
}

fn handle_conn(mut stream: TcpStream) {
    let mut reader = stream.try_clone().unwrap();
    io::copy(&mut reader, &mut stream).unwrap();
}
```

こちらは接続ごとに OS スレッドを1つ起動します。そして `try_clone()` が必要です。

なぜ複製が要るのか。`io::copy` は `&mut reader` と `&mut writer` の
2つの可変参照を要求します。同じ `stream` への可変参照は同時に1つしか作れません。
これは前章で見た「所有権が型に現れる」ことの帰結です。
`try_clone()` はファイルディスクリプタを複製（dup）して、
同じソケットを指す別の `TcpStream` を作ります。OS のレベルでは
同じ接続への2つのハンドルです。

Go ではこの問題が起きません。`conn` はインターフェース値で、
コピーしても同じ接続を指し、排他制御は型の外にあります。

## どちらが正しいか

どちらも正しい、が答えです。ただし代償の払い方が違います。

- Go は「書くときの平易さ」を取り、排他の誤りを防ぐ責任を実行時と開発者に残しました
- Rust は「誤りを書けなくする」ことを取り、複製という明示的な手続きを要求しました

スレッドと goroutine の差も同じ構図です。Rust の std は素のブロッキングと
OS スレッドを提供し、非同期が欲しければ mio や tokio のイベントループを
自分で理解する必要があります。Go はイベントループをランタイムに隠し、
ブロッキングに見えるコードで書かせます。

「隠すか、表に出すか」。これが2つの言語を貫く設計の軸です。
