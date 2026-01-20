// Interactive CLI REPL for debugging illumos event ports.

use reedline_repl_rs::Repl;
use reedline_repl_rs::clap::{Arg, Command, value_parser};
use std::io;

mod commands;
mod port;
mod sockets;
mod state;

fn build_accept_command() -> Command {
    Command::new("accept").about("Accept a connection on the server socket")
}

fn build_connect_command() -> Command {
    Command::new("connect").about("Connect to a remote address").arg(
        Arg::new("addr")
            .help("Address in format IP:PORT (e.g., 127.0.0.1:8080)")
            .required(true),
    )
}

fn build_associate_command() -> Command {
    Command::new("associate")
        .about("Associate a file descriptor with the event port")
        .arg(
            Arg::new("fd")
                .help("File descriptor ID")
                .required(true)
                .value_parser(value_parser!(u32)),
        )
        .arg(
            Arg::new("events")
                .help("Events to monitor (POLLIN, POLLOUT, or POLLIN|POLLOUT)")
                .required(true),
        )
}

fn build_dissociate_command() -> Command {
    Command::new("dissociate")
        .about("Dissociate a file descriptor from the event port")
        .arg(
            Arg::new("fd")
                .help("File descriptor ID")
                .required(true)
                .value_parser(value_parser!(u32)),
        )
}

fn build_read_command() -> Command {
    Command::new("read")
        .about("Read from a file descriptor")
        .arg(
            Arg::new("fd")
                .help("File descriptor ID")
                .required(true)
                .value_parser(value_parser!(u32)),
        )
        .arg(
            Arg::new("nbytes")
                .help("Number of bytes to read (default: 100)")
                .value_parser(value_parser!(usize)),
        )
}

fn build_write_command() -> Command {
    Command::new("write")
        .about("Write to a file descriptor")
        .arg(
            Arg::new("fd")
                .help("File descriptor ID")
                .required(true)
                .value_parser(value_parser!(u32)),
        )
        .arg(
            Arg::new("nbytes")
                .help("Number of bytes to write")
                .required(true)
                .value_parser(value_parser!(usize)),
        )
}

fn build_poll_command() -> Command {
    Command::new("poll")
        .about("Poll for events on the event port (non-blocking)")
}

fn build_list_command() -> Command {
    Command::new("list").about("Show all tracked file descriptors")
}

fn main() -> io::Result<()> {
    // Create the event port.
    let port_fd = port::create_port()?;
    println!("Created event port (FD: {})", port_fd);

    // Create the server socket.
    let (server_listener, server_fd, server_addr) = sockets::create_server()?;
    println!("Server listening on {} (FD: {})", server_addr, server_fd);

    // Initialize state.
    let state =
        state::ReplState::new(port_fd, server_listener, server_fd, server_addr);

    // Build the banner.
    let banner = format!(
        r#"Welcome to portplay - illumos event port REPL

Server listening on: {}
Event port FD: {}

Available commands:
  accept                - Accept connection on server socket
  connect ADDR:PORT     - Connect to remote address
  associate FD EVENTS   - Associate FD with port (POLLIN, POLLOUT, POLLIN|POLLOUT)
  dissociate FD         - Remove FD from port
  read FD [NBYTES]      - Read up to NBYTES (default: 100)
  write FD NBYTES       - Write NBYTES of dummy data
  poll                  - Check for events (non-blocking)
  list                  - Show tracked file descriptors
  help [COMMAND]        - Show help
  exit                  - Quit

Note: Event ports use one-shot semantics. After retrieving an event with 'poll',
      you must re-associate the FD to receive more events.
"#,
        server_addr, port_fd
    );

    // Build and run the REPL.
    let mut repl = Repl::new(state)
        .with_name("portplay")
        .with_version("0.1.0")
        .with_description("illumos event port debugger")
        .with_banner(&banner)
        .with_command(build_accept_command(), commands::cmd_accept)
        .with_command(build_connect_command(), commands::cmd_connect)
        .with_command(build_associate_command(), commands::cmd_associate)
        .with_command(build_dissociate_command(), commands::cmd_dissociate)
        .with_command(build_read_command(), commands::cmd_read)
        .with_command(build_write_command(), commands::cmd_write)
        .with_command(build_poll_command(), commands::cmd_poll)
        .with_command(build_list_command(), commands::cmd_list);

    match repl.run() {
        Ok(()) => Ok(()),
        Err(e) => {
            eprintln!("REPL error: {}", e);
            std::process::exit(1);
        }
    }
}
