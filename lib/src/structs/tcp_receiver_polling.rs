use std::{fmt::Display, io::{Error}, net::TcpStream, str::FromStr, sync::{Arc, Mutex}, thread, time::Duration};

use crate::{traits::Receiver, utils::net::{get_data, keep_connection_alive}};

pub struct TcpReceiverPolling<T> {
    data: Arc<Mutex<Result<T, std::io::Error>>>,
}

impl<T: Sync + Send + 'static> TcpReceiverPolling<T>
where
    T: FromStr,
    <T as FromStr>::Err: Display
{
    pub fn new(addr: &str, port: &str) -> Self {
        let stream = keep_connection_alive(addr, port);

        let data = Arc::new(Mutex::new(Err(Error::new(
            std::io::ErrorKind::InvalidData,
            "invalid data"
        ))));
        let data_clone = Arc::clone(&data);

        let stream_cloned = stream.clone();

        thread::spawn(move || { 
            loop {
                *data_clone.lock().unwrap() = receive(&stream_cloned);

                thread::sleep(Duration::from_millis(100));
            }
        });


        let receiver = TcpReceiverPolling {
            data,
        };

        receiver
    }
}

impl<T> Receiver<T> for TcpReceiverPolling<T>
where
    T: FromStr + Clone,
    <T as FromStr>::Err: Display
{
    fn recv(&self) -> Result<T, Error> {
        let guard = self.data.lock().unwrap();

        let result = match &*guard {
            Ok(value) => Ok(value.clone()),
            Err(e) => Err(Error::new(e.kind(), e.to_string())),
        };

        result
    }
}

fn receive<T>(stream: &Arc<Mutex<Result<TcpStream, std::io::Error>>>) -> Result<T, std::io::Error>
where 
    T: FromStr,
    <T as FromStr>::Err: Display
{
    let mut stream_borrowed = stream.lock().unwrap();

    let result = match &mut *stream_borrowed {
        Ok(stream) => {
            get_data::<T>(stream)
        }
        Err(error) => Err(std::io::Error::new(
            error.kind(),
            error.to_string()
        ))
    };

    result
}
