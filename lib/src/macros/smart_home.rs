#[macro_export]
macro_rules! smart_home {
    ([ $( ( $room_key:expr, [ $( ( $device_key:expr, $device:expr ) ),* $(,)? ] ) ),* $(,)? ]) => {{
        use $crate::{smart_room, structs::{smart_home::SmartHome}};

        let mut home = SmartHome::new();

        $(
            let room = smart_room!( [  $( ( $device_key, $device ) ),* ] );

            home.add_room($room_key.to_string(), room);
        )*

        home
    }};
}

#[cfg(test)]
mod test {
    use crate::{
        structs::{data::SocketData, mock_communicator::MockCommunicator, mock_receiver::MockReceiver, smart_socket::SmartSocket, smart_thermometer::SmartThermometer},
        traits::DisplayState,
    };

    #[test]
    fn test_macro_smart_home() {
        let recv = MockReceiver::new(20.0);
        let comm = MockCommunicator::new(SocketData {
            power: 200,
            state: false,
        });
        let home = smart_home!([(
            "livingroom",
            [
                ("thermometer", SmartThermometer::new(recv)),
                ("socket", SmartSocket::new(comm)),
            ]
        )]);

        assert_eq!(
            home.get_device_ref("livingroom".to_string(), "thermometer".to_string())
                .unwrap()
                .display(),
            "20°C"
        )
    }
}
