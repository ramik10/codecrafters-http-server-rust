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
                let status_lines = match &req[..] {
                    "GET / HTTP/1.1" => "HTTP/1.1 200 OK",
                    _ => "HTTP/1.1 404 Not Found",
                };
                // println!("req: {}",req);
                let response = format!("{status_lines}\r\n\r\n");
                 let steams =  _stream.write_all(response.as_bytes());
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
