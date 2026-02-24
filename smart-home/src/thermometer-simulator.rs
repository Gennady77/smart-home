use std::{io::{self, Write}, sync::{Arc, Mutex}, thread, time::Duration};

use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};

use rand::Rng;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("The server is running on 127.0.0.1:8080");

    let shared_temperature = Arc::new(Mutex::new(20.0));

    let emulator_temperature = shared_temperature.clone();

    thread::spawn(move || {
        println!("The thermometer data emulator is running");

        loop {
            thread::sleep(Duration::from_millis(1000));

            let mut rnd = rand::rng();
            let random_number = rnd.random_range(0.0..6.0);

            if let Ok(mut data) = emulator_temperature.lock() {
                *data = 20.0 + random_number;

                print!("\rCurrent temperature is {:.1}", data);

                io::stdout().flush().unwrap();
            }
        }
    });

    loop {
        let (mut socket, addr) = listener.accept().await?;

        let client_data = shared_temperature.clone();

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
                let command = received_data.trim();

                let response = if let Ok(data) = client_data.lock() {
                    match command {
                        "get_data" => format!("{}", data),
                        _ => format!("unknown_command"),
                    }
                } else {
                    "ERROR: Cannot access shared data\n".to_string()
                };

                if let Err(e) = socket.write_all(response.as_bytes()).await {
                    eprintln!("Recording error for {}: {}", addr, e);
                }

                buf = [0; 1024];
            }
        });
    }
}