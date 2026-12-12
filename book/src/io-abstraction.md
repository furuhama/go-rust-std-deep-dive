# 1. io という抽象化

ファイルを読む。ソケットから読む。メモリ上のバッファから読む。
これらは全部「バイト列を読み出す」という同じ操作です。
Go と Rust は、どちらもこの操作を小さなインターフェース（トレイト）に抽象化しました。

## Go：io.Reader と io.Writer

```go
type Reader interface {
    Read(p []byte) (n int, err error)
}

type Writer interface {
    Write(p []byte) (n int, err error)
}
```

メソッドが1つだけ。これ以上小さくできない抽象化です。
ファイル（`*os.File`）、TCP接続（`net.Conn`）、バイトバッファ（`*bytes.Buffer`）、
圧縮ストリーム、暗号化ストリーム。すべてがこの2つのどちらか、あるいは両方を満たします。

この小ささが合成を生みます。`io.MultiReader` は複数の Reader を連結し、
`io.TeeReader` は読みながら別の Writer にも複製し、`io.LimitReader` は読み取り量を制限します。
どれも Reader を受け取って Reader を返すだけなので、自由に重ねられます。

注目すべきは、バッファの所有権です。`Read(p []byte)` は、呼び出し側が用意した
スライスに書き込みます。読み手がバッファを持ち回る設計なので、
アロケーションの制御は呼び出し側にあります。

## Rust：Read と Write

```rust
pub trait Read {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>;
}

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize>;
    fn flush(&mut self) -> io::Result<()>;
}
```

形はよく似ています。バッファは呼び出し側が用意し、そこに書き込む。
Go の設計が Rust にも、あるいはその逆に、影響し合っていることが分かります。

違いは所有権が型に現れることです。`&mut self` は「この読み手は同時に
1つの場所からしか読めない」ことを型で保証します。Go では同じ `net.Conn` を
複数の goroutine から読むコードもコンパイルが通ります（そして壊れます）。
Rust では、そもそも書けません。

合成の道具も揃っています。`Read::take` は LimitReader 相当、`Read::chain` は
MultiReader 相当、`Read::tee` は TeeReader 相当です。ただしこちらは
ジェネリクスで型が組み上がるため、合成するたびに新しい型が生まれます。
Go のインターフェースが実行時の動的ディスパッチで合成するのと対照的です。

## 小さな抽象化、大きな帰結

どちらも「メソッド1つの抽象化」という同じ出発点に立っています。
違いは、その抽象化に何を背負わせるかです。

- Go：合成の自由さと平易さを優先し、誤用は実行時の問題として残す
- Rust：所有権と排他を型に背負わせ、誤用をコンパイル時に止める

この違いは、次章のエコーサーバで具体的なコードの差として現れます。
