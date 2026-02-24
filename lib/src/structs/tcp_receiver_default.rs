use std::{fmt::{Display}, io::Error, marker::PhantomData, net::TcpStream, str::FromStr, sync::{Arc, Mutex}};

use crate::{structs::{real_tcp_connection_factory::RealTcpConnectionFactory, real_tcp_delivery_data_factory::RealTcpDeliveryDataFactory, real_tcp_sending_data_factory::RealTcpSendingDataFactory}, traits::{Receiver, Sender, TcpConnectionFactory, TcpDataDeliveryFactory, TcpDataSendingFactory}, utils::net::set_data};

pub struct TcpReceiverDefault<
    DeliveredData,
    F = RealTcpConnectionFactory,
    Delivery = RealTcpDeliveryDataFactory,
    Sending = RealTcpSendingDataFactory
>
where
    F: TcpConnectionFactory,
    Delivery: TcpDataDeliveryFactory<DeliveredData>,
    Sending: TcpDataSendingFactory,
{
    stream: Arc<Mutex<Result<TcpStream, Error>>>,
    factory: F,
    delivery_factory: Delivery,
    sending_factory: Sending,
    _phantom: PhantomData<DeliveredData>,
}

impl<DeliveredData, F, Delivery, Sending> TcpReceiverDefault<DeliveredData, F, Delivery, Sending>
where
    F: TcpConnectionFactory + Default,
    Delivery: TcpDataDeliveryFactory<DeliveredData> + Default,
    Sending: TcpDataSendingFactory + Default,
{
    pub fn new(addr: &str, port: &str) -> Self {
        let factory = F::default();
        let delivery_factory = Delivery::default();
        let sending_factory = Sending::default();
        let stream = factory.create_connection(addr, port);

        TcpReceiverDefault {
            stream,
            factory,
            delivery_factory,
            sending_factory,
            _phantom: PhantomData,
        }
    }

    pub fn with_factory(factory: F, delivery_factory: Delivery, sending_factory: Sending, addr: &str, port: &str) -> Self {
        let stream = factory.create_connection(addr, port);

        TcpReceiverDefault {
            stream,
            factory,
            delivery_factory,
            sending_factory,
            _phantom: PhantomData,
        }
    }
}

impl<DeliveredData, F, Delivery, Sending> Receiver<DeliveredData> for TcpReceiverDefault<DeliveredData, F, Delivery, Sending>
where
    DeliveredData: FromStr,
    <DeliveredData as FromStr>::Err: Display,
    F: TcpConnectionFactory,
    Delivery: TcpDataDeliveryFactory<DeliveredData>,
    Sending: TcpDataSendingFactory,
{
    fn recv(&self) -> Result<DeliveredData, Error> {
        let mut guard = self.stream.lock().unwrap();

        let result = match &mut *guard {
            Ok(stream) => {
                self.delivery_factory.deliver_data(stream)
            },
            Err(error) => Err(std::io::Error::new(
                error.kind(),
                error.to_string()
            ))
        };

        result
    }
}

impl<T> Sender for TcpReceiverDefault<T>
where
    T: FromStr,
    <T as FromStr>::Err: Display,
{
    fn send(&self, message: &str) -> Result<(), Error> {
        let mut guard = self.stream.lock().unwrap();

        let result = match &mut *guard {
            Ok(stream) => {
                self.sending_factory.send_data(stream, message)
            },
            Err(error) => Err(std::io::Error::new(
                error.kind(),
                error.to_string()
            ))
        };

        result
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Error, net::{TcpListener, TcpStream}, str::FromStr, sync::{Arc, Mutex}, thread::{self}};

    use crate::{structs::{mock_sending_factory::MockSendingFactory, tcp_receiver_default::TcpReceiverDefault}, traits::{Receiver, TcpConnectionFactory, TcpDataDeliveryFactory}};

    fn get_available_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    fn setup_tcp_server() -> (thread::JoinHandle<()>, u16){
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        let handle = thread::spawn(move || {
            match listener.accept() {
                Ok((_, addr)) => {
                    println!("🔴 Test client connected from {}", addr);
                },
                Err(err) => {
                    println!("🔴 Error: {}", err);
                }
            }
        });

        (handle, port)
    }

    #[derive(Copy, Clone, Default, Debug)]
    struct MockDeliveredData {}

    impl FromStr for MockDeliveredData {
        type Err = String;

        fn from_str(_s: &str) -> Result<Self, Self::Err> {
            Ok(MockDeliveredData {})
        }
    }

    #[derive(Default)]
    pub struct MockConnectionFactory {
        pub should_succeed: bool,
    }

    impl MockConnectionFactory {
        pub fn new() -> Self {
            Self {
                should_succeed: true,
            }
        }

        pub fn with_success(mut self) -> Self {
            self.should_succeed = true;
            self
        }
    }

    impl TcpConnectionFactory for MockConnectionFactory {
        fn create_connection(&self, addr: &str, port: &str) -> Arc<Mutex<Result<TcpStream, Error>>> {
            if self.should_succeed {
                Arc::new(Mutex::new(TcpStream::connect(format!("{}:{}", addr, port)).map_err(|_| {
                    std::io::Error::new(std::io::ErrorKind::Other, "Mock successful connection")
                })))
            } else {
                Arc::new(Mutex::new(Err(std::io::Error::new(
                    std::io::ErrorKind::ConnectionRefused,
                    "Mock connection refused"
                ))))
            }
        }
    }

    #[derive(Default)]
    pub struct MockDeliveryFactory<DeliveredData>
    where
        DeliveredData: Copy + Default
    {
        pub should_succeed: bool,
        delivered_data: DeliveredData,
    }

    impl<DeliveredData> MockDeliveryFactory<DeliveredData>
    where
        DeliveredData: Copy + Default
    {
        pub fn new(delivered_data: DeliveredData) -> Self {
            Self {
                should_succeed: true,
                delivered_data,
            }
        }

        pub fn with_success(mut self) -> Self {
            self.should_succeed = true;
            self
        }

        pub fn with_failure(mut self) -> Self {
            self.should_succeed = false;
            self
        }

        pub fn with_delivered_data(mut self, delivered_data: DeliveredData) -> Self {
            self.delivered_data = delivered_data;

            self
        }
    }

    impl<DeliveredData> TcpDataDeliveryFactory<DeliveredData> for MockDeliveryFactory<DeliveredData>
    where
        DeliveredData: Copy + Default
    {
        fn deliver_data(&self, _stream: &mut TcpStream) -> Result<DeliveredData, Error> {
            if self.should_succeed {
                Ok(self.delivered_data.clone())
            } else {
                Err(
                    std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "invalid mock data"
                ))
            }
        }
    }



    #[test]
    fn test_recv_success() {
        let (server_handle, port) = setup_tcp_server();

        let delivered_data =  20.0;
        let factory = MockConnectionFactory::new().with_success();
        let delivery_factory = MockDeliveryFactory::new(delivered_data).with_success();
        let sending_factory = MockSendingFactory::new().with_success();
        let receiver =
            TcpReceiverDefault::with_factory(factory, delivery_factory, sending_factory, "127.0.0.1", &port.to_string());

        let res = receiver.recv();
        
        assert_eq!(res.unwrap(), 20.0);

        server_handle.join().unwrap();
    }

    #[test]
    fn test_recv_failure() {
        let (server_handle, port) = setup_tcp_server();

        let delivered_data =  20.0;
        let factory = MockConnectionFactory::new().with_success();
        let delivery_factory = MockDeliveryFactory::new(delivered_data).with_failure();
        let sending_factory = MockSendingFactory::new().with_success();
        let receiver =
            TcpReceiverDefault::with_factory(factory, delivery_factory, sending_factory,  "127.0.0.1", &port.to_string());

        let res = receiver.recv();
        
        assert!(res.is_err());

        server_handle.join().unwrap();
    }
}
