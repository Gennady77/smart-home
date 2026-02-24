#[macro_export]
macro_rules! smart_room {
    ([ $( ( $key:expr, $device:expr ) ),* $(,)? ]) => {
        {
            use $crate::{structs::{smart_room::SmartRoom, smart_device::SmartDevice}};

            let mut smart_room = SmartRoom::new();

            $(
                smart_room.add_device($key.to_string(), SmartDevice::from($device));
            )*

            smart_room
        }
    };
}

#[cfg(test)]
mod test {
    use crate::{structs::{mock_receiver::MockReceiver, smart_thermometer::SmartThermometer}, traits::DisplayState};

    #[test]
    fn test_macro_smart_room() {
        let recv = MockReceiver::new(20.0);
        let room = smart_room!([("thermometer", SmartThermometer::new(recv))]);

        assert_eq!(room.devices.len(), 1);
        assert_eq!(
            room.get_device("thermometer".to_string())
                .unwrap()
                .display(),
            "20°C"
        );
    }
}
