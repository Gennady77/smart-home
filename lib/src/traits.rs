use std::{io::Error, net::TcpStream, sync::{Arc, Mutex}};

pub trait Switcher {
    fn switch_on(&mut self) -> Result<(), Error>;
    fn switch_off(&mut self) -> Result<(), Error>;
}

pub trait DisplayState {
    fn display(&self) -> String;
}

pub trait Receiver<T> {
    fn recv(&self) -> Result<T, Error>;
}

pub trait Sender {
    fn send(&self, message: &str) -> Result<(), Error>;
}

pub trait Communicator<ReceiveData>: Receiver<ReceiveData> + Sender {}

pub trait TcpConnectionFactory {
    fn create_connection(&self, addr: &str, port: &str) -> Arc<Mutex<Result<TcpStream, Error>>>;
}

pub trait TcpDataDeliveryFactory<Data> {
    fn deliver_data(&self, stream: &mut TcpStream) -> Result<Data, Error>;
}

pub trait TcpDataSendingFactory {
    fn send_data(&self, stream: &mut TcpStream, message: &str) -> Result<(), Error>;
}
