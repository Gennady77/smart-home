use std::{fmt::Display, str::FromStr};

use crate::{traits::TcpDataDeliveryFactory, utils::net::get_data};

#[derive(Default)]
pub struct RealTcpDeliveryDataFactory;

impl<Data> TcpDataDeliveryFactory<Data> for RealTcpDeliveryDataFactory
where 
    Data: FromStr,
    <Data as FromStr>::Err: Display
{
    fn deliver_data(&self, stream: &mut std::net::TcpStream) -> Result<Data, std::io::Error> {
        get_data::<Data>(stream)
    }
}
