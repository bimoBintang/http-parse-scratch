mod parser;

use std::net::TcpListener;
use std::io::{Read, Write};


fn main() {
    let listener = TcpListener::bind("0.0.0.0:8000").unwrap();

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let mut request_data = Vec::new();
        let mut buffer = [0; 512];
        let mut parsed_request = None;

        // Loop untuk terus membaca data dari TcpStream sampai request lengkap
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => break, // Koneksi ditutup oleh client
                Ok(n) => {
                    request_data.extend_from_slice(&buffer[..n]);
                    // Coba parsing data request yang sudah dibaca sejauh ini
                    if let Some(req) = parser::parse_http_request(&request_data) {
                        parsed_request = Some(req);
                        break;
                    }
                }
                Err(e) => {
                    eprintln!("Error membaca stream: {}", e);
                    break;
                }
            }
        }

        if let Some(req) = parsed_request {
            println!("Parsed Request: {} {}", req.method, req.path);
            println!("Headers:");
            for (name, value) in &req.headers {
                println!("{}: {}", name, value);
            }
            if !req.body.is_empty() {
                println!("Body: {}", String::from_utf8_lossy(&req.body));
            }
        }

        // Prepare a simple HTTP response
        let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 13\r\n\r\nHello, world!";

        // Write the response back to the client
        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("Error menulis respon: {}", e);
        }
        if let Err(e) = stream.flush() {
            eprintln!("Error flush stream: {}", e);
        }
    }
}