use crate::traits::{DisplayState, Receiver};

pub struct SmartThermometer {
    recv: Box<dyn Receiver<f32> + Send + 'static>,
}

impl SmartThermometer {
    pub fn new(recv: impl Receiver<f32> + Send + 'static) -> Self {
        SmartThermometer {
            recv: Box::new(recv),
        }
    }

    pub fn get_temperature(&self) -> Option<f32> {
        match self.recv.recv() {
            Ok(value) => Some(value),
            Err(_) => None,
        }
    }
}

impl DisplayState for SmartThermometer {
    fn display(&self) -> String {
        match self.get_temperature() {
            Some(val) => format!("{}°C", val),
            None => format!("n/a"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{structs::{mock_receiver::MockReceiver, smart_thermometer::SmartThermometer}, traits::{DisplayState}};


    #[test]
    fn test_get_temperature_success() {
        let receiver = MockReceiver::new(20.0);
        let thermo = SmartThermometer::new(receiver);

        assert_eq!(thermo.get_temperature(), Some(20.0));
    }

    #[test]
    fn test_get_temperature_failure() {
        let receiver = MockReceiver::new(20.0).with_failure();
        let thermo = SmartThermometer::new(receiver);

        assert_eq!(thermo.get_temperature(), None);
    }

    #[test]
    fn test_display_success() {
        let receiver = MockReceiver::new(20.0);
        let thermo = SmartThermometer::new(receiver);

        assert_eq!(thermo.display(), "20°C");
    }

    #[test]
    fn test_display_failure() {
        let receiver = MockReceiver::new(20.0).with_failure();
        let thermo = SmartThermometer::new(receiver);

        assert_eq!(thermo.display(), "n/a");
    }
}
