use std::{fmt::Display, io::{Error, ErrorKind, Read, Write}, net::TcpStream, str::FromStr, sync::{Arc, Mutex}, thread, time::Duration};

pub fn keep_connection_alive(addr: &str, port: &str) -> Arc<Mutex<Result<TcpStream, std::io::Error>>> {
    let url = format!("{}:{}", addr, port);
    let not_connected_error = Err(Error::new(
        std::io::ErrorKind::NotConnected,
        "Not connected yet"
    ));
    let stream: Arc<Mutex<Result<TcpStream, std::io::Error>>> = Arc::new(Mutex::new(not_connected_error));

    let stream_cloned = stream.clone();

    thread::spawn(move || {
        let mut current_connect: Option<TcpStream> = None;

        loop {
            if is_connected(&current_connect) {
                thread::sleep(Duration::from_millis(1000));

                continue;
            }

            match TcpStream::connect(&url) {
                Ok(attempt) => {
                    current_connect = Some(attempt.try_clone().unwrap());
                    *stream_cloned.lock().unwrap() = Ok(attempt);
                },
                Err(error) => {
                    current_connect = None;
                    *stream_cloned.lock().unwrap() = Err(error);
                }
            };

            thread::sleep(Duration::from_millis(1000));
        }
    });

    stream
}

pub fn get_data<T>(stream: &mut TcpStream) -> Result<T, Error>
where 
    T: FromStr,
    <T as FromStr>::Err: Display
{
    stream.write_all(b"get_data")?;

    let mut buf = [0; 1024];

    let n = stream.read(&mut buf)?;

    let response_data = String::from_utf8_lossy(&buf[..n]);

    let result = response_data.parse::<T>().map_err(|e| std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("Failed to parse temperature data '{}': {}", response_data, e)
    ));

    result
}

pub fn set_data(stream: &mut TcpStream, message: String) -> Result<(), Error> {
    stream.write_all(format!("{}", message).as_bytes())?;

    let mut buf = [0; 1024];

    let n = stream.read(&mut buf)?;

    let response_data = String::from_utf8_lossy(&buf[..n]);

    match response_data.parse::<String>() {
        Ok(response) => {
            if response == "ok" {
                return Ok(());
            } else {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("server error: {}", response)
                ));
            }
        },
        Err(e) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("Failed to parse temperature data '{}': {}", response_data, e)
        ))
    }
}

fn is_connected(stream: &Option<TcpStream>) -> bool {
    let mut stream = match stream {
        Some(s) => s,
        None => return false,
    };

    if let Err(_) = stream.set_write_timeout(Some(Duration::from_secs(0))) {
        return false;
    }

    let mut buf = [0u8; 1];

    match stream.read(&mut buf) {
        Ok(0) => false,
        Ok(_) => true,
        Err(e) => {
            if e.kind() == ErrorKind::WouldBlock {
                true
            } else {
                false
            }
        }
    }
}
