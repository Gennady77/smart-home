use std::collections::HashMap;

use crate::{structs::smart_device::SmartDevice, traits::DisplayState};

pub struct SmartRoom {
    pub devices: HashMap<String, SmartDevice>,
}

impl SmartRoom {
    pub fn new() -> Self {
        SmartRoom {
            devices: HashMap::new(),
        }
    }

    pub fn get_device(&self, key: String) -> Option<&SmartDevice> {
        self.devices.get(&key)
    }

    pub fn get_device_mut(&mut self, key: String) -> Option<&mut SmartDevice> {
        self.devices.get_mut(&key)
    }

    pub fn add_device(&mut self, key: String, device: SmartDevice) {
        self.devices.insert(key, device);
    }

    pub fn remove_device(&mut self, key: String) {
        self.devices.remove(&key);
    }
}

impl From<HashMap<String, SmartDevice>> for SmartRoom {
    fn from(value: HashMap<String, SmartDevice>) -> Self {
        SmartRoom { devices: value }
    }
}

impl DisplayState for SmartRoom {
    fn display(&self) -> String {
        let mut result: Vec<String> = vec![];

        result.reserve(self.devices.len());

        for (key, device) in self.devices.iter() {
            result.push(format!("\t{}: {}", key, device.display()));
        }

        result.join("\n")
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use crate::{
        enums::device::Device,
        structs::{
            mock_receiver::MockReceiver, smart_device::SmartDevice, smart_room::SmartRoom, smart_thermometer::SmartThermometer
        },
        traits::DisplayState,
    };

    fn device_setup() -> SmartDevice {
        let recv = MockReceiver::new(20.0);
        let thermometer = SmartThermometer::new(recv);
        SmartDevice::new(Device::Thermometer(thermometer))
    }

    fn room_setup(device_key: String) -> (SmartRoom, String) {
        let device = device_setup();
        let display_of_device = device.display();

        let devices = HashMap::from([(device_key.to_string(), device)]);

        (SmartRoom::from(devices), display_of_device)
    }

    #[test]
    fn test_smart_room_get_device_success() {
        let device_key = "thermometer1";

        let (room, display_of_device) = room_setup(device_key.to_string());

        let retrieved = room.get_device(device_key.to_string());
        assert_eq!(retrieved.unwrap().display(), display_of_device);
    }

    #[test]
    #[should_panic]
    fn test_smart_room_get_device_invalid_key() {
        let device_key = "thermometer1";

        let (room, display_of_device) = room_setup(device_key.to_string());

        let retrieved = room.get_device("wrong key".to_string());
        assert_eq!(
            retrieved.expect("invalid device key").display(),
            display_of_device
        );
    }

    #[test]
    fn test_smart_room_add_device() {
        let device = device_setup();
        let display_device = device.display();

        let mut room = SmartRoom::new();

        room.add_device("thermometer".to_string(), device);

        assert_eq!(
            room.get_device("thermometer".to_string())
                .unwrap()
                .display(),
            display_device
        );
    }

    #[test]
    fn test_smart_room_remove_device_success() {
        let device_key = "thermometer1";
        let (mut room, _) = room_setup(device_key.to_string());

        room.remove_device(device_key.to_string());

        let retrieved = room.get_device(device_key.to_string());

        assert!(retrieved.is_none());
    }
}
