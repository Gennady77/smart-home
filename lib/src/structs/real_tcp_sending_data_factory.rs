use std::net::TcpStream;

use crate::{traits::TcpDataSendingFactory, utils::net::set_data};

#[derive(Default)]
pub struct RealTcpSendingDataFactory {}

impl TcpDataSendingFactory for RealTcpSendingDataFactory {
    fn send_data(&self, stream: &mut TcpStream, message: &str) -> Result<(), std::io::Error> {
        set_data(stream, String::from(message))
    }
}
