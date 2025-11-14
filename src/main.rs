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
    loop {      
                let mut close_connection = false;
                let mut buffer = [0; 1024];
                let bytes_read = match stream.read(&mut buffer) {
                    Ok(0) => {
                        // Connection closed by client
                        return;
                    }
                    Ok(n) => n,
                    Err(e) => {
                        println!("error reading from stream: {}", e);
                        return;
                    }
                };
                let req = String::from_utf8_lossy(&buffer[..bytes_read]);
                println!("{}",req);
                let mut lines = req.lines();
                let temp_lines: Vec<&str> = lines.collect();
                for temp_line in &temp_lines{
                    if temp_line.contains(&"Connection: close"){
                        close_connection=true;
                    }
                }
                let line = &temp_lines[0];
                let parts: Vec<&str> = line.split_ascii_whitespace().collect();
                let method = parts[0];
                let path = parts[1];
                
                let status_lines = if method=="GET" && path=="/" {
                    format!("HTTP/1.1 200 OK\r\n\r\n")
                } else if method == "GET" && path.starts_with("/echo/") {
                    let msg = &path["/echo/".len()..];
                    let res = msg.to_string();
                    let line2 = temp_lines[2];
                    let mut should_gzip = false;
                    println!("checking line: {}", line2);
                    let parts: Vec<&str> = line2.split_ascii_whitespace().collect();
                    should_gzip = parts.contains(&"gzip,") || parts.contains(&"gzip");
                    
                    
                    if should_gzip {
                        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
                        if encoder.write_all(res.as_bytes()).is_err() {
                            return;
                        }
                        let compressed_data = match encoder.finish() {
                            Ok(data) => data,
                            Err(_) => return,
                        };
                        
                        let headers = 
                        
                        if close_connection==true{
                        format!(
                            "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n",
                            compressed_data.len()
                        )} else {
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n",
                                compressed_data.len()
                            )   
                        };
                        
                        if stream.write_all(headers.as_bytes()).is_err() {
                            return;
                        }
                        if stream.write_all(&compressed_data).is_err() {
                            return;
                        }
                        if stream.flush().is_err() {
                            return;
                        }
                        
                        String::new()
                    } else {
                        if close_connection==true{
                        format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}", res.len(), res)
                        } else {
                            format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}", res.len(), res)

                        }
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
                        if close_connection==true{
                        line = format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",_content.len(),text);
                        } else {
                        line = format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",_content.len(),text);
                        }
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
                    let mut status_line= String::new();
                    if temp_lines.len()>5 {
                        let line3 = temp_lines[5];
                           let created =  fs::create_dir_all(&dir);
                           match created {
                               Ok(_)=>{
                                 let create_path = format!("{}{}", &dir,filename);
                                 let creation = fs::write(create_path, line3);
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
                    println!("{status_line}");
                    status_line
                } else if method == "GET" && path =="/user-agent" {
                    if close_connection==true{
                        let line2 = temp_lines[3];
                    println!("{}", line2);
                    let parts2: Vec<&str> = line2.split_ascii_whitespace().collect();
                    let agent = parts2[1];
                    println!("agent: {}",agent);
                    format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",agent.len(),agent)
                    } else {
                        let line2 = temp_lines[2];
                    println!("{}", line2);
                    let parts2: Vec<&str> = line2.split_ascii_whitespace().collect();
                    let agent = parts2[1];
                    println!("agent: {}",agent);
                    format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",agent.len(),agent)
                        
                    }
                } else {
                    format!("HTTP/1.1 404 Not Found\r\n\r\n")
                };
                
                if !status_lines.is_empty() {
                    match stream.write_all(status_lines.as_bytes()) {
                        Ok(_) => {
                            stream.flush().unwrap();
                           
                            println!("response sent");
                        }
                        Err(e) => {
                            println!("error: {}", e);
                        }
                    }
                } else {
                    println!("response sent (gzip)");
                }
                if close_connection==true{
                    break;
                }
            }
}
