// Interactive CLI REPL for debugging illumos event ports.

use reedline_repl_rs::Repl;
use reedline_repl_rs::clap::{Arg, Command, value_parser};
use std::io;
use std::net::SocketAddr;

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
                .help("File descriptor")
                .required(true)
                .value_parser(value_parser!(i32)),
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
                .help("File descriptor")
                .required(true)
                .value_parser(value_parser!(i32)),
        )
}

fn build_read_command() -> Command {
    Command::new("read")
        .about("Read from a file descriptor")
        .arg(
            Arg::new("fd")
                .help("File descriptor")
                .required(true)
                .value_parser(value_parser!(i32)),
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
                .help("File descriptor")
                .required(true)
                .value_parser(value_parser!(i32)),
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

/// Updates the prompt after each command with the command counter.
fn update_prompt(
    context: &mut state::ReplState,
) -> reedline_repl_rs::Result<Option<String>> {
    context.command_count += 1;
    Ok(Some(format!(
        "portplay@{} [{}]",
        context.hostname, context.command_count
    )))
}

/// Gets the system hostname.
fn get_hostname() -> String {
    let mut buf = vec![0u8; 256];
    let result = unsafe {
        libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len())
    };

    if result == 0 {
        // Find the null terminator.
        if let Some(nul_pos) = buf.iter().position(|&c| c == 0) {
            buf.truncate(nul_pos);
        }
        String::from_utf8(buf).unwrap_or_else(|_| "unknown".to_string())
    } else {
        "unknown".to_string()
    }
}

fn main() -> io::Result<()> {
    // Parse command-line arguments.
    let matches = Command::new("portplay")
        .version("0.1.0")
        .about("Interactive CLI REPL for debugging illumos event ports")
        .arg(
            Arg::new("listen")
                .help("Listen address (e.g., 127.0.0.1:8080)")
                .value_name("ADDR")
                .index(1),
        )
        .get_matches();

    // Parse the optional listen address.
    let listen_addr =
        if let Some(addr_str) = matches.get_one::<String>("listen") {
            Some(addr_str.parse::<SocketAddr>().map_err(|e| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Invalid listen address: {}", e),
                )
            })?)
        } else {
            None
        };

    // Get the system hostname.
    let hostname = get_hostname();

    // Create the event port.
    let port_fd = port::create_port()?;
    println!("Created event port (FD: {})", port_fd);

    // Create the server socket.
    let (server_listener, server_fd, server_addr) =
        sockets::create_server(listen_addr)?;
    println!("Server listening on {} (FD: {})", server_addr, server_fd);

    // Initialize state.
    let state = state::ReplState::new(
        port_fd,
        server_listener,
        server_fd,
        server_addr,
        hostname.clone(),
    );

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
"#,
        server_addr, port_fd
    );

    // Build and run the REPL.
    let prompt_name = format!("portplay@{} [0]", hostname);
    let mut repl = Repl::new(state)
        .with_name(&prompt_name)
        .with_version("0.1.0")
        .with_description("illumos event port debugger")
        .with_banner(&banner)
        .without_clock()
        .with_on_after_command(update_prompt)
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
