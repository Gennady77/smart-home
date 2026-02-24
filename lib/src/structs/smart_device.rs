use std::io::Error;

use crate::{
    enums::device::Device, structs::{smart_socket::SmartSocket, smart_thermometer::SmartThermometer}, traits::{DisplayState, Switcher}
};

pub struct SmartDevice {
    device: Device,
}

impl<'a> SmartDevice {
    pub fn new(initial_device: Device) -> Self {
        SmartDevice {
            device: initial_device,
        }
    }
}

impl<'a> Switcher for SmartDevice {
    fn switch_on(&mut self) -> Result<(), Error> {
        match &mut self.device {
            Device::Socket(s) => s.switch_on(),
            Device::Thermometer(_t) => Ok(()),
        }
    }

    fn switch_off(&mut self) -> Result<(), Error> {
        match &mut self.device {
            Device::Socket(s) => s.switch_off(),
            Device::Thermometer(_t) => Ok(()),
        }
    }
}

impl DisplayState for SmartDevice {
    fn display(&self) -> String {
        let state = match &self.device {
            Device::Thermometer(t) => t.display(),
            Device::Socket(s) => s.display(),
        };
        format!("{}", state)
    }
}

impl From<SmartThermometer> for SmartDevice {
    fn from(thermometer: SmartThermometer) -> Self {
        SmartDevice {
            device: Device::Thermometer(thermometer),
        }
    }
}

impl From<SmartSocket> for SmartDevice {
    fn from(socket: SmartSocket) -> Self {
        SmartDevice {
            device: Device::Socket(socket),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{enums::device::Device, structs::{data::SocketData, mock_communicator::MockCommunicator, mock_receiver::MockReceiver, smart_device::SmartDevice, smart_socket::SmartSocket, smart_thermometer::SmartThermometer}, traits::{DisplayState, Switcher}};

    fn get_socket() -> SmartSocket {
        let communicator = MockCommunicator::new(SocketData {
            power: 500,
            state: true,
        });
        
        SmartSocket::new(communicator)
    }

    fn get_thermometer() -> SmartThermometer {
        let receiver = MockReceiver::new(20.0);
        SmartThermometer::new(receiver)
    }

    #[test]
    fn test_smart_device_creation() {
        let socket = get_socket();
        let device_socket = SmartDevice::new(Device::Socket(socket));

        let thermometer = get_thermometer();
        let device_thermometer = SmartDevice::new(Device::Thermometer(thermometer));

        assert!(matches!(device_socket.device, Device::Socket(_)));
        assert!(matches!(device_thermometer.device, Device::Thermometer(_)));
    }

    #[test]
    fn test_from_implementations() {
        let socket = get_socket();
        let device: SmartDevice = socket.into();

        assert!(matches!(device.device, Device::Socket(_)));

        let thermometer = get_thermometer();
        let device: SmartDevice = thermometer.into();

        assert!(matches!(device.device, Device::Thermometer(_)));
    }

    #[test]
    fn test_switcher_for_socket_success() {
        let communicator = MockCommunicator::new(SocketData {
            power: 500,
            state: false,
        });
        let socket = SmartSocket::new(communicator.clone());
        let mut device = SmartDevice::new(Device::Socket(socket));

        assert!(device.switch_on().is_ok());
        assert_eq!(communicator.get_last_message(), "set_state:on");

        assert!(device.switch_off().is_ok());
        assert_eq!(communicator.get_last_message(), "set_state:off");
    }

    #[test]
    fn test_switcher_for_socket_failure() {
        let communicator = MockCommunicator::new(SocketData {
            power: 500,
            state: false,
        }).with_failure();
        let socket = SmartSocket::new(communicator.clone());
        let mut device = SmartDevice::new(Device::Socket(socket));

        assert!(device.switch_on().is_err());
        assert_eq!(communicator.get_last_message(), "set_state:on");

        assert!(device.switch_off().is_err());
        assert_eq!(communicator.get_last_message(), "set_state:off");
    }

    #[test]
    fn test_switcher_for_thermometer_success() {
        let receiver = MockReceiver::new( 20.0);
        let thermometer = SmartThermometer::new(receiver.clone());
        let mut device = SmartDevice::new(Device::Thermometer(thermometer));

        assert!(device.switch_on().is_ok());
        assert!(device.switch_off().is_ok());
    }

    #[test]
    fn test_display_state() {
        let socket = get_socket();
        let device_socket = SmartDevice::new(Device::Socket(socket));
        let thermometer = get_thermometer();
        let device_thermometer = SmartDevice::new(Device::Thermometer(thermometer));

        assert_eq!(device_socket.display(), "500W");
        assert_eq!(device_thermometer.display(), "20°C");
    }
}
