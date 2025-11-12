use std::io::{BufRead, BufReader, Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

use bytes::buf;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    // TODO: Uncomment the code below to pass the first stage
    //
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    
    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                let reader = BufReader::new(&_stream);
                let req = reader.lines().next().unwrap().unwrap();
                let mut parts = req.split_ascii_whitespace();
                let method = parts.next().unwrap();
                let path = parts.next().unwrap();
                let status_lines = if method=="GET" && path=="/" {
                    format!("HTTP/1.1 200 OK\r\n\r\n")
                } else if method == "GET" && path.starts_with("/echo/") {
                    let msg = &path["/echo/".len()..];
                    let res = msg.to_string();
                    format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",res.len(),res)
                } else {
                    format!("HTTP/1.1 404 Not Found\r\n\r\n")
                };
                
                // println!("req: {}",req);
                 let steams =  _stream.write_all(status_lines.as_bytes());
                 match steams {
                    Ok(_) => {
                        println!("response sent");
                    }
                    Err(e) => {
                        println!("error: {}", e);
                    }
                 }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
