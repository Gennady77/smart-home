use std::io::Error;

use crate::{structs::data::SocketData, traits::{Communicator, DisplayState, Receiver, Sender, Switcher}};

pub trait SocketReceiver: Receiver<SocketData> + Sender {}

pub struct SmartSocket {
    recv: Box<dyn Communicator<SocketData>>
}

impl SmartSocket {
    pub fn new(recv: impl Communicator<SocketData> + 'static) -> Self {
        SmartSocket {
            recv: Box::new(recv),
        }
    }

    pub fn get_power(&self) -> Option<u16> {
        match self.recv.recv() {
            Ok(data) => Some(data.power),
            Err(_) => None,
        }
    }

    pub fn get_state(&self) -> Option<bool> {
        match self.recv.recv() {
            Ok(data) => Some(data.state),
            Err(_) => None,
        }
    }

    pub fn get_data(&self) -> Option<SocketData> {
        match self.recv.recv() {
            Ok(data) => Some(data),
            Err(_) => None,
        }
    }
}

impl DisplayState for SmartSocket {
    fn display(&self) -> String {
        match self.recv.recv() {
            Ok(data) => {
                if data.state {
                    return format!("{}W", data.power)
                } else {
                    return "off".to_string()
                }
            },
            Err(_) => "n/a".to_string(),
        }
    }
}

impl Switcher for SmartSocket {
    fn switch_on(&mut self) -> Result<(), Error> {
        self.recv.send("set_state:on")
    }

    fn switch_off(&mut self) -> Result<(), Error> {
        self.recv.send("set_state:off")
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, io::{Error, ErrorKind}, rc::Rc};

    use crate::{structs::{mock_communicator::MockCommunicator, smart_socket::{SocketData, SmartSocket}}, traits::{Communicator, DisplayState, Receiver, Sender, Switcher}};

    struct MockReceiver {
        inner: Rc<RefCell<MockReceiverInner>>
    }

    struct MockReceiverInner {
        data: SocketData,
        last_message: String,
        should_fail: bool,
    }

    impl MockReceiver {
        fn new(power: u16, state: bool) -> Self {
            MockReceiver {
                inner: Rc::new(RefCell::new(MockReceiverInner {
                    data: SocketData { power, state },
                    last_message: String::new(),
                    should_fail: false,
                }))
            }
        }

        fn with_failure(self) -> Self {
            self.inner.borrow_mut().should_fail = true;

            self
        }

        fn get_last_message(&self) -> String {
            self.inner.borrow().last_message.clone()
        }
    }

    impl Receiver<SocketData> for MockReceiver {
        fn recv(&self) -> Result<SocketData, Error> {
            if self.inner.borrow().should_fail {
                Err(Error::new(ErrorKind::Other, "Mock error"))
            } else {
                Ok(SocketData {
                    power: self.inner.borrow().data.power,
                    state: self.inner.borrow().data.state,
                })
            }
        }
    }

    impl Sender for MockReceiver {
        fn send(&self, message: &str) -> Result<(), Error> {
            self.inner.borrow_mut().last_message = message.to_string();

            if self.inner.borrow().should_fail {
                Err(Error::new(ErrorKind::Other, "Mock error"))
            } else {
                Ok(())
            }
        }
    }

    impl Clone for MockReceiver {
        fn clone(&self) -> Self {
            Self {
                inner: self.inner.clone()
            }
        }
    }

    impl Communicator<SocketData> for MockReceiver {}

    #[test]
    fn test_get_power_success() {
        let receiver = MockCommunicator::new(SocketData {
            power: 500,
            state: false,
        });

        let socket = SmartSocket::new(receiver);

        assert_eq!(socket.get_power(), Some(500));
    }

    #[test]
    fn test_get_power_failure() {
        let receiver = MockReceiver::new(500, true).with_failure();

        let socket = SmartSocket::new(receiver);

        assert_eq!(socket.get_power(), None);
    }

    #[test]
    fn test_get_state_success() {
        let receiver = MockReceiver::new(500, false);

        let socket = SmartSocket::new(receiver);

        assert_eq!(socket.get_state(), Some(false));
    }

    #[test]
    fn test_get_state_failure() {
        let receiver = MockReceiver::new(500, false).with_failure();

        let socket = SmartSocket::new(receiver);

        assert_eq!(socket.get_state(), None);
    }

    #[test]
    fn test_get_data_failure() {
        let receiver = MockReceiver::new(750, true).with_failure();
        let socket = SmartSocket::new(receiver);
        
        assert_eq!(socket.get_data(), None);
    }

    #[test]
    fn test_display_state_on() {
        let receiver = MockReceiver::new(500, true);
        let socket = SmartSocket::new(receiver);
        
        assert_eq!(socket.display(), "500W");
    }

    #[test]
    fn test_display_state_off() {
        let receiver = MockReceiver::new(500, false);
        let socket = SmartSocket::new(receiver);
        
        assert_eq!(socket.display(), "off");
    }

    #[test]
    fn test_display_state_error() {
        let receiver = MockReceiver::new(500, true).with_failure();
        let socket = SmartSocket::new(receiver);
        
        assert_eq!(socket.display(), "n/a");
    }

    #[test]
    fn test_switch_on() {
        let receiver = MockReceiver::new(0, false);
        let receiver_cloned = receiver.clone();
        let mut socket = SmartSocket::new(receiver);
        
        assert!(socket.switch_on().is_ok());

        assert_eq!(receiver_cloned.get_last_message(), "set_state:on");
    }

    #[test]
    fn test_switch_off() {
        let receiver = MockReceiver::new(500, true);
        let receiver_cloned = receiver.clone();
        let mut socket = SmartSocket::new(receiver);

        assert!(socket.switch_off().is_ok());

        assert_eq!(receiver_cloned.get_last_message(), "set_state:off");
    }

    #[test]
    fn test_multiple_operations() {
        let receiver = MockReceiver::new(1000, true);
        let socket = SmartSocket::new(receiver);
        
        assert_eq!(socket.get_power(), Some(1000));
        assert_eq!(socket.get_state(), Some(true));
        assert_eq!(socket.display(), "1000W");
    }

    #[test]
    fn test_zero_power() {
        let receiver = MockReceiver::new(0, true);
        let socket = SmartSocket::new(receiver);
        
        assert_eq!(socket.get_power(), Some(0));
        assert_eq!(socket.display(), "0W");
    }
}
