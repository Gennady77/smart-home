use std::collections::HashMap;

use crate::{
    structs::{not_found_error::NotFoundError, smart_device::SmartDevice, smart_room::SmartRoom},
    traits::DisplayState,
};

pub struct SmartHome {
    pub rooms: HashMap<String, SmartRoom>,
}

impl SmartHome {
    pub fn new() -> SmartHome {
        SmartHome {
            rooms: HashMap::new(),
        }
    }

    pub fn from(rooms: HashMap<String, SmartRoom>) -> SmartHome {
        SmartHome { rooms }
    }

    pub fn get_room(&self, key: String) -> Option<&SmartRoom> {
        self.rooms.get(&key)
    }

    pub fn get_room_mut(&mut self, key: String) -> Option<&mut SmartRoom> {
        self.rooms.get_mut(&key)
    }

    pub fn add_room(&mut self, key: String, room: SmartRoom) {
        self.rooms.insert(key, room);
    }

    pub fn remove_room(&mut self, key: String) -> Result<SmartRoom, NotFoundError> {
        match self.rooms.remove(&key) {
            Some(result) => return Ok(result),
            None => return Err(NotFoundError {
                entity: "room".to_string(),
                key
            }),
        }
    }

    pub fn get_device_ref(
        &self,
        room_key: String,
        device_key: String,
    ) -> Result<&SmartDevice, NotFoundError> {
        let room = self
            .get_room(room_key.clone())
            .ok_or_else(|| NotFoundError {
                entity: "room".to_string(),
                key: room_key,
            })?;

        let device = room
            .get_device(device_key.clone())
            .ok_or_else(|| NotFoundError {
                entity: "device".to_string(),
                key: device_key,
            })?;

        Ok(device)
    }

    pub fn get_device_mut(
        &mut self,
        room_key: String,
        device_key: String,
    ) -> Result<&mut SmartDevice, NotFoundError> {
        let room = self
            .get_room_mut(room_key.clone())
            .ok_or_else(|| NotFoundError {
                entity: "room".to_string(),
                key: room_key,
            })?;

        let device = room
            .get_device_mut(device_key.clone())
            .ok_or_else(|| NotFoundError {
                entity: "device".to_string(),
                key: device_key,
            })?;

        Ok(device)
    }
}

impl From<Vec<(String, SmartRoom)>> for SmartHome {
    fn from(value: Vec<(String, SmartRoom)>) -> Self {
        let mut home = SmartHome::new();

        for (room_key, room) in value {
            home.add_room(room_key, room);
        }

        home
    }
}

impl<'a> DisplayState for SmartHome {
    fn display(&self) -> String {
        let mut result: Vec<String> = vec![];

        result.reserve(self.rooms.len());

        for (key, room) in self.rooms.iter() {
            result.push(format!("{}:\n{}\n", key, room.display()));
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
            mock_receiver::MockReceiver, not_found_error::NotFoundError, smart_device::SmartDevice, smart_home::SmartHome, smart_room::SmartRoom, smart_thermometer::SmartThermometer
        }, traits::DisplayState
    };

    fn room_setup(device_key: String) -> (SmartRoom, String) {
        let recv = MockReceiver::new(20.0);
        let thermometer = Device::Thermometer(SmartThermometer::new(recv));
        let device = SmartDevice::new(thermometer);
        let display_of_device = device.display();

        let devices = HashMap::from([(device_key, device)]);

        (SmartRoom::from(devices), display_of_device)
    }

    fn home_setup(room_key: String, device_key: String) -> (SmartHome, String, String) {
        let (room, display_of_device) = room_setup(device_key);
        let display_of_room = room.display();

        let rooms = HashMap::from([(room_key, room)]);

        (SmartHome::from(rooms), display_of_room, display_of_device)
    }

    #[test]
    fn test_get_room_success() {
        let device_key = "thermometer";
        let room_key = "livingroom";
        let (home, display_of_room, _) = home_setup(room_key.to_string(), device_key.to_string());

        let retrieved_home = home.get_room("livingroom".to_string());

        assert_eq!(retrieved_home.unwrap().display(), display_of_room);
    }

    #[test]
    fn test_get_room_invalid_key() {
        let device_key = "thermometer";
        let room_key = "livingroom";
        let (home, _, _) = home_setup(room_key.to_string(), device_key.to_string());

        let retrieved_room = home.get_room("invalid key".to_string());

        assert!(retrieved_room.is_none())
    }

    #[test]
    fn test_set_room() {
        let device_key = "thermometer";
        let (room, _) = room_setup(device_key.to_string());
        let room_display = room.display();
        let mut home = SmartHome::new();

        home.add_room("livingroom".to_string(), room);

        assert_eq!(
            home.get_room("livingroom".to_string()).unwrap().display(),
            room_display
        );
    }

    #[test]
    fn test_smart_home_remove_room() {
        let device_key = "thermometer";
        let room_key = "livingroom";
        let (mut home, _, _) = home_setup(room_key.to_string(), device_key.to_string());

        let result = home.remove_room(room_key.to_string());

        assert!(result.is_ok());
    }

    #[test]
    fn test_smart_home_get_device_ref_success() {
        let device_key = "thermometer";
        let room_key = "livingroom";
        let (home, _, display_of_device) = home_setup(room_key.to_string(), device_key.to_string());

        let retrieved_device = home
            .get_device_ref(room_key.to_string(), device_key.to_string())
            .unwrap();

        assert_eq!(retrieved_device.display(), display_of_device);
    }

    #[test]
    fn test_smart_home_get_device_ref_fail() {
        let device_key = "thermometer";
        let room_key = "livingroom";
        let (home, _, _) = home_setup(room_key.to_string(), device_key.to_string());

        let result = home.get_device_ref(room_key.to_string(), "invalid key".to_string());

        let err = match result {
            Err(error) => error,
            _ => NotFoundError {
                entity: "ignore".to_string(),
                key: "ignore".to_string(),
            },
        };

        assert_eq!(
            format!("{}", err),
            "entity 'device' with key 'invalid key' id not found"
        );
    }
}
