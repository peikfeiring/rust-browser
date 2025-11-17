use std::{io::{Read, Write}, net::TcpStream};
use anyhow::{Result, anyhow};

struct Url {
    host: String,
    path: String,
}

impl Url {
    fn parse(raw: &str) -> Result<Self> {
        let after_scheme = raw
            .split_once("://")
            .ok_or_else(|| anyhow!("missing scheme"))?
            .1;

        let (host, path) = after_scheme
            .split_once('/')
            .map(|(h, p)| (h, format!("/{}", p)))
            .unwrap_or((after_scheme, "/".to_owned()));

        if host.is_empty() {
            return Err(anyhow!("missing host"));
        }

        Ok(Self {
            host: host.to_owned(),
            path,
        })
    }

    fn request(self) -> Result<String> {
        let request: String = format!(
            "GET {} HTTP/1.0\r\nHost: {}\r\n\r\n",
            self.path, self.host
        );

        let address: String = format!("{}:80", self.host);
    
        println!("Trying to connect to {:?}", address);
        let mut stream = TcpStream::connect(address)?;

        stream.write_all(request.as_bytes())?;
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf);
        let response = String::from_utf8_lossy(&buf);
        Ok(response.to_string())
    }
    
}


fn fetch(url: &str) -> Result<String> {
    let url = Url::parse(url)?;
    let body = url.request()?;
    Ok(body)                         
}

fn main() {

    let response = fetch("http://example.com/").unwrap();

    println!("{:?}", response)   

}


