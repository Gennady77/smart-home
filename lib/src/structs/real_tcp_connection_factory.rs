use std::{io::Error, net::TcpStream, sync::{Arc, Mutex}};

use crate::{traits::TcpConnectionFactory, utils::net::keep_connection_alive};

#[derive(Default)]
pub struct RealTcpConnectionFactory;

impl TcpConnectionFactory for RealTcpConnectionFactory {
    fn create_connection(&self, addr: &str, port: &str) -> Arc<Mutex<Result<TcpStream, Error>>> {
        keep_connection_alive(addr, port)
        
    }
}
