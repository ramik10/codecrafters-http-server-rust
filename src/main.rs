use std::{env, fs::{self, read}, io::{BufRead, BufReader, Read, Write}, net::TcpStream, str};
#[allow(unused_imports)]
use std::net::TcpListener;
use flate2::Compression;
use flate2::write::GzEncoder;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    // TODO: Uncomment the code below to pass the first stage
    //
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    
    for stream in listener.incoming() {
        match stream {
            Ok(_stream) => {
                std::thread::spawn( move|| handle_connection(_stream));
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(mut stream:TcpStream){
    println!("accepted new connection");
                let mut buffer = [0; 1024];
                let bytes_read = stream.read(&mut buffer).unwrap();
                let req = String::from_utf8_lossy(&buffer[..bytes_read]);
                println!("{}",req);
                let mut lines = req.lines();
                let line = lines.next().unwrap();
                let parts: Vec<&str> = line.split_ascii_whitespace().collect();
                let method = parts[0];
                let path = parts[1];
                
                let status_lines = if method=="GET" && path=="/" {
                    format!("HTTP/1.1 200 OK\r\n\r\n")
                } else if method == "GET" && path.starts_with("/echo/") {
                    let msg = &path["/echo/".len()..];
                    let res = msg.to_string();
                    let line2 = lines.nth(1);
                    let mut should_gzip = false;
                    
                    if let Some(line) = line2 {
                        println!("checking line: {}", line);
                        let parts: Vec<&str> = line.split_ascii_whitespace().collect();
                        should_gzip = parts.contains(&"gzip,") || parts.contains(&"gzip");
                    }
                    
                    if should_gzip {
                        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
                        encoder.write_all(res.as_bytes()).unwrap();
                        let compressed_data = encoder.finish().unwrap();
                        
                        let headers = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n",
                            compressed_data.len()
                        );
                        
                        stream.write_all(headers.as_bytes()).unwrap();
                        stream.write_all(&compressed_data).unwrap();
                        
                        String::new()
                    } else {
                        format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}", res.len(), res)
                    }
                } else if method == "GET" && path.starts_with("/files/") {
                    let argv = env::args().collect::<Vec<String>>();
                    let dir = argv[2].clone();
                    println!("{}",dir);
                    let msg = &path["/files/".len()..];
                    let filename = msg.to_string();
                    // let mut file = fs::File::open(format!("{}{}",dir,filename)).unwrap();
                    // let mut buffer = [0; 1024];
                    // let content = file.read(&mut buffer[..]).unwrap();
                    let content = fs::read(format!("{}{}",dir,filename));
                    let mut line = String::new();
                    match content {
                        Ok(_content)=>{
                            let text = str::from_utf8(&_content).unwrap();
                        line = format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",_content.len(),text);
                        
                        }
                        Err(e)=>{
                           line =  format!("HTTP/1.1 404 Not Found\r\n\r\n");
                        }
                    };
                    line
                } else if method == "POST" && path.starts_with("/files/") {
                    let argv = env::args().collect::<Vec<String>>();
                    let dir = argv[2].clone();
                    println!("{}",dir);
                    let msg = &path["/files/".len()..];
                    let filename = msg.to_string();
                    let line3 = lines.nth(4);
                    let mut status_line= String::new();
                    match line3 {
                        Some(line)=>{
                           let created =  fs::create_dir_all(&dir);
                           match created {
                               Ok(_)=>{
                                 let create_path = format!("{}{}", &dir,filename);
                                 let creation = fs::write(create_path, line);
                                 match creation {
                                     Ok(_)=>{
                                        status_line =format!("HTTP/1.1 201 Created\r\n\r\n");
                                     }
                                     Err(_e)=>{
                                        status_line =  format!("HTTP/1.1 500 file creation error\r\n\r\n");
                                     }
                                 }
                               }
                               Err(e)=>{
                                println!("{}",e);
                                status_line =  format!("HTTP/1.1 500 dir error\r\n\r\n");
                               }
                           }
                        }
                        None =>{

                        }
                    }
                    println!("{status_line}");
                    status_line
                } else if method == "GET" && path =="/user-agent" {
                    let line2 = lines.nth(1).unwrap();
                    println!("{}", line2);
                    let parts2: Vec<&str> = line2.split_ascii_whitespace().collect();
                    let agent = parts2[1];
                    format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",agent.len(),agent)
                } else {
                    format!("HTTP/1.1 404 Not Found\r\n\r\n")
                };
                
                if !status_lines.is_empty() {
                    let steams = stream.write_all(status_lines.as_bytes());
                    match steams {
                        Ok(_) => {
                            println!("response sent");
                        }
                        Err(e) => {
                            println!("error: {}", e);
                        }
                    }
                } else {
                    println!("response sent (gzip)");
                }
}
