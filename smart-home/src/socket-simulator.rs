use std::{sync::{Arc,Mutex}, thread, time::Duration};

use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8081").await?;
    println!("The server is running on 127.0.0.1:8081");

    let shared_data = Arc::new(Mutex::new (Socket {
        power: 0,
        state: false,
    }));

    loop {
        let (mut socket, addr) = listener.accept().await?;

        let client_data = Arc::clone(&shared_data);

        tokio::spawn(async move {
            let mut buf = [0; 1024];

            loop {
                let n = match socket.read(&mut buf).await {
                    Ok(0) => return,
                    Ok(n) => n,
                    Err(e) => {
                        eprint!("reading error {}", e);
                        return;
                    }
                };

                let received_data = String::from_utf8_lossy(&buf[..n]);
                let raw_data = received_data.trim();
                let parts: Vec<&str> = raw_data.splitn(2, ":").collect();

                let (command, payload) = match parts.len() {
                    1 => (parts[0], ""),
                    2 => (parts[0], parts[1]),
                    _ => ("unknown", ""),
                };

                let response = if let Ok(mut data) = client_data.lock() {
                    match command {
                        "get_data" => format!("{}", data),
                        "set_state" => {
                            match payload {
                                "on" => {
                                    data.state = true;
                                    format!("OK")
                                }
                                "off" => {
                                    data.state = false;
                                    format!("OK")
                                },
                                _ => format!("ERROR: invalid payload"),
                            }
                        },
                        _ => format!("unknown_command"),
                    }
                } else {
                    "ERROR: Cannot access shared data\n".to_string()
                };

                if let Err(e) = socket.write_all(response.as_bytes()).await {
                    eprintln!("Recording error for {}: {}", addr, e);
                };

                buf = [0; 1024];
            }
        });

        thread::sleep(Duration::from_millis(50));
    }
}

struct Socket {
    power: u32,
    state: bool,
}
