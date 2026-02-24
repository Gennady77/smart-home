use std::{cell::RefCell, io::{Error, ErrorKind}, rc::Rc};

use crate::traits::{Communicator, Receiver, Sender};

pub struct MockCommunicator<ReceiveData: Copy> {
        inner: Rc<RefCell<MockCommunicatorInner<ReceiveData>>>
    }

struct MockCommunicatorInner<ReceiveData> {
    data: ReceiveData,
    last_message: String,
    should_fail: bool,
}

impl<ReceiveData: Copy> MockCommunicator<ReceiveData> {
    pub fn new(data: ReceiveData) -> Self {
        MockCommunicator {
            inner: Rc::new(RefCell::new(MockCommunicatorInner {
                data,
                last_message: String::new(),
                should_fail: false,
            }))
        }
    }

    pub fn with_failure(self) -> Self {
        self.inner.borrow_mut().should_fail = true;

        self
    }

    pub fn get_last_message(&self) -> String {
        self.inner.borrow().last_message.clone()
    }
}

impl<ReceiveData: Copy> Receiver<ReceiveData> for MockCommunicator<ReceiveData> {
    fn recv(&self) -> Result<ReceiveData, Error> {
        if self.inner.borrow().should_fail {
            Err(Error::new(ErrorKind::Other, "Mock error"))
        } else {
            Ok(self.inner.borrow().data)
        }
    }
}

impl<ReceiveData: Copy> Sender for MockCommunicator<ReceiveData> {
    fn send(&self, message: &str) -> Result<(), Error> {
        self.inner.borrow_mut().last_message = message.to_string();

        if self.inner.borrow().should_fail {
            Err(Error::new(ErrorKind::Other, "Mock error"))
        } else {
            Ok(())
        }
    }
}

impl<ReceiveData: Copy> Clone for MockCommunicator<ReceiveData> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone()
        }
    }
}

impl<ReceiveData: Copy> Communicator<ReceiveData> for MockCommunicator<ReceiveData> {}
