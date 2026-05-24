

pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub fn parse_http_request(buffer: &[u8]) -> Option<HttpRequest> {
    // 1. sediakan buffer penampung untuk Arry header semetara
    let mut headers = [httparse::EMPTY_HEADER; 64];
    let mut req = httparse::Request::new(&mut headers);

    // 2. parsing bagian http request, jika parsing berhasil maka akan mengembalikan jumlah byte yang sudah diparsing
    // httparse::Status::Complete(amt) => amt, jika parsing berhasil maka akan mengembalikan jumlah byte yang sudah diparsing
    let amt = match req.parse(buffer) {
        Ok(httparse::Status::Complete(amt)) => amt,
        _ => return None,
    };

    // 3. ambil data method, path, dan headers dari hasil parsing
    let method = req.method?.to_string();
    let path = req.path?.to_string();

    // 4. konversi array header httparse menjadi vector tuple (String, String)
    let mut parsed_headers = Vec::new();
    let mut content_length = 0;

    for header in headers.iter() {
        let name = header.name.to_string();
        let value = String::from_utf8_lossy(header.value).to_string();

        // cari tahu ukuran body dengan mencari header Content-Length
        if name.to_lowercase() == "content-length" {
            content_length = value.trim().parse::<usize>().unwrap_or(0);
        }
        parsed_headers.push((name, value));
    }

    // 5. potong bagian body dari buffer berdasarkan jumlah byte yang sudah diparsing dan ukuran body yang didapat dari header Content-Length
    let body_slice = &buffer[amt..];

    // pastikan body yang diambil sesuai dengan ukuran yang ditentukan oleh Content-Length
    let body = if content_length > 0 {
        if body_slice.len() >= content_length {
            body_slice[..content_length].to_vec()
        } else {
            return None;
        }
    } else {
        Vec::new()
    };

    // 6. Kembalikan hasil parsing dalam bentuk struct HttpRequest
    Some(HttpRequest { 
        method, 
        path, 
        headers: parsed_headers, 
        body, 
    })
}
