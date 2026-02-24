use std::{io::{self, Write}, net::IpAddr};

use clap::{value_parser, Arg, ArgAction, Command};
use lib::{smart_home, smart_thermometer_tcp, structs::{smart_home::SmartHome, smart_room::SmartRoom, smart_thermometer::SmartThermometer}, traits::DisplayState};

use anyhow::{Result};
use regex::Regex;

fn main() -> Result<()> {
    println!("Добро пожаловать в Умный Дом");
    println!("Введите 'help' для списка команд");

    let bath_thermometer = smart_thermometer_tcp!("127.0.0.1", "8080");

    let mut home = smart_home!([
        (
            "bathroom",
            [
                ("bath thermometer", bath_thermometer),
            ]
        ),
    ]);

    loop {
        print!("smart-home> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let args = shlex::split(input).unwrap_or_else(|| input.split_whitespace().map(|s| s.to_string()).collect());

        if args.is_empty() {
            continue;
        }

        match handle_command(&args, &mut home) {
            Ok(should_exit) => {
                if should_exit {
                    break;
                }
            }
            Err(e) => {
                println!("Ошибка: {}", e);
            }
        };
    }

    Ok(())
    
}

fn handle_command(args: &[String], home: &mut SmartHome) -> Result<bool> {
    let matches = create_cli().try_get_matches_from(args)?;

    match matches.subcommand() {
        Some(("display", _)) => {
            println!("{}", home.display());
        }
        Some(("add-room", sub_m)) => {
            let name = sub_m.get_one::<String>("name").expect("name").clone();

            let room = SmartRoom::new();

            home.add_room(name, room);
        }
        Some(("remove-room", sub_m)) => {
            let name = sub_m.get_one::<String>("name").expect("name").clone();

            if let Err(error) = home.remove_room(name) {
                println!("Error: {}", error);
            } else {
                print!("Ok")
            }
        }
        Some(("add-socket", sub_m)) => {
            let room_name = sub_m.get_one::<String>("room-name").unwrap();
            let ip = sub_m.get_one::<IpAddr>("ip").unwrap();
            let port = sub_m.get_one::<u16>("port").unwrap();
            
        }
        _ => {
            println!("Неизвестная команда. Введите 'help' для справки.");
        }
    }

    Ok(false)
}

fn create_cli() -> Command {
    Command::new("home")
        .about("This command is for smart home management")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("display")
            .about("display rooms and devices in home")
        )
        .subcommand(
            Command::new("add-room")
            .about("add a room to the home")
            .arg(
                Arg::new("name")
                .long("name")
                .action(ArgAction::Set)
                .value_parser(validate_identifier)
                .required(true)
                .help("room ID")
            )
        )
        .subcommand(
            Command::new("remove-room")
            .about("remove a room from the home")
            .arg(
                Arg::new("name")
                .long("name")
                .action(ArgAction::Set)
                .value_parser(validate_identifier)
                .required(true)
                .help("room ID")
            )
        )
        .subcommand(
            Command::new("add-socket")
            .about("adds a socket to the selected room")
            .arg(
                Arg::new("room_name")
                .long("room-name")
                .action(ArgAction::Set)
                .value_parser(validate_identifier)
                .required(true)
                .help("room ID")
            )
            .arg(
                Arg::new("ip")
                .long("ip")
                .action(ArgAction::Set)
                .value_parser(value_parser!(IpAddr))
                .required(true)
                .help("the network address of the device")
            )
            .arg(
                Arg::new("port")
                .long("port")
                .action(ArgAction::Set)
                .value_parser(value_parser!(u16).range(0..=65535))
                .required(true)
                .help("the network port of the device")
            )
        )
}

fn validate_identifier(value: &str) -> Result<String, String> {
    let re = Regex::new(r"[a-zA-Z0-9_]+$").unwrap();
    
    if re.is_match(value) {
        Ok(value.to_string())
    } else {
        Err(String::from("The value must contain only latin letters, numbers, and underscores."))
    }
}
