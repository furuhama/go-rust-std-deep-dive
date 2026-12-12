// Phase 1: Rust echo server
//
// 仕様は ../README.md を参照。
// ヒント: TcpListener::bind -> incoming() ループ -> thread::spawn で handle_conn
// エコー本体は io::copy(&mut reader, &mut writer)。
// TcpStream は Read と Write の両方を実装するが、同じ値を両方に渡すには
// try_clone() で複製する必要がある。なぜか、を考えるのが本題。
use std::net::{TcpListener, TcpStream};

const ADDR: &str = "127.0.0.1:8080";

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind(ADDR)?;
    println!("listening on {ADDR}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // TODO: thread::spawn で handle_conn を起動する
                let _ = stream;
            }
            Err(e) => eprintln!("accept: {e}"),
        }
    }
    Ok(())
}

fn handle_conn(stream: TcpStream) {
    let peer = stream.peer_addr().ok();
    println!("connected: {peer:?}");
    // TODO: try_clone して io::copy でエコーする。結果（バイト数とエラー）をログする
    println!("disconnected: {peer:?}");
}
