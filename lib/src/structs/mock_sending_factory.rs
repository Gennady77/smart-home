use std::{cell::RefCell, io::{Error, ErrorKind}};

use crate::traits::TcpDataSendingFactory;

#[derive(Default)]
pub struct MockSendingFactory {
    pub should_succeed: bool,
    last_message: RefCell<String>,
}

impl MockSendingFactory {
    pub fn new() -> Self {
        Self {
            should_succeed: true,
            last_message: RefCell::new(String::new())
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
}

impl TcpDataSendingFactory for MockSendingFactory {
    fn send_data(&self, _stream: &mut std::net::TcpStream, message: &str) -> Result<(), Error> {
        *self.last_message.borrow_mut() = message.to_string();

        if self.should_succeed {
            Ok(())
        } else {
            Err(Error::new(
                ErrorKind::Other,
                "Mock sending data failure"
            ))
        }
    }
}
