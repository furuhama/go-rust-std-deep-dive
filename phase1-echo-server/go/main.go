// Phase 1: Go echo server
//
// 仕様は ../README.md を参照。
// ヒント: net.Listen -> Accept ループ -> go handleConn(conn)
// エコー本体は io.Copy(conn, conn) の一行で書ける。なぜそれで動くのかを考えるのが本題。
package main

import (
	"log"
	"net"
)

const addr = "127.0.0.1:8080"

func main() {
	ln, err := net.Listen("tcp", addr)
	if err != nil {
		log.Fatalf("listen: %v", err)
	}
	log.Printf("listening on %s", addr)

	for {
		conn, err := ln.Accept()
		if err != nil {
			log.Printf("accept: %v", err)
			continue
		}
		// TODO: goroutine で handleConn を起動する
		_ = conn
	}
}

func handleConn(conn net.Conn) {
	defer conn.Close()
	log.Printf("connected: %s", conn.RemoteAddr())
	// TODO: io.Copy でエコーする。戻り値（バイト数とエラー）をログする
	log.Printf("disconnected: %s", conn.RemoteAddr())
}
