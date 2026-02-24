use std::io::Error;

use crate::traits::Receiver;

#[derive(Clone)]
pub struct  MockReceiver<T: Copy> {
    data: T,
    should_fail: bool,
}

impl<T: Copy> MockReceiver<T> {
    pub fn new(data: T) -> Self {
        MockReceiver {
            data,
            should_fail: false,
        }
    }

    pub fn with_failure(mut self) -> Self {
        self.should_fail = true;

        self
    }
}

impl<T: Copy> Receiver<T> for MockReceiver<T> {
    fn recv(&self) -> Result<T, Error> {
        if self.should_fail {
            Err(Error::new(std::io::ErrorKind::Other, "mock error"))
        } else {
            Ok(self.data)
        }
    }
}
