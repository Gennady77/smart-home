#[macro_export]
macro_rules! smart_thermometer_tcp {
    ($addr:expr, $port: expr) => {
        {
            use $crate::structs::tcp_receiver_default::TcpReceiverDefault;

            let tcp_receiver: TcpReceiverDefault<f32> = TcpReceiverDefault::new($addr, $port);

            let smart_thermometer = SmartThermometer::new(tcp_receiver);

            smart_thermometer
        }
    }
}
