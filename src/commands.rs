// REPL command handlers.

use crate::state::{FdType, ReplState};
use reedline_repl_rs::Result;
use reedline_repl_rs::clap::ArgMatches;

/// Accepts a connection on the server socket.
pub fn cmd_accept(
    _args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    match crate::sockets::accept_connection(&state.server_listener) {
        Ok(Some((stream, fd, addr))) => {
            state.add_fd(
                stream,
                fd,
                FdType::AcceptedConnection,
                addr.to_string(),
            );
            Ok(Some(format!("Accepted connection from {} (FD: {})", addr, fd)))
        }
        Ok(None) => Ok(Some("No pending connections".to_string())),
        Err(e) => Ok(Some(format!("Error accepting: {}", e))),
    }
}

/// Connects to a remote address.
pub fn cmd_connect(
    args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    let addr_str = args.get_one::<String>("addr").unwrap();

    let addr = match crate::sockets::parse_socket_addr(addr_str) {
        Ok(a) => a,
        Err(e) => return Ok(Some(format!("Error: {}", e))),
    };

    match crate::sockets::create_connection(addr) {
        Ok((stream, fd)) => {
            state.add_fd(
                stream,
                fd,
                FdType::OutgoingConnection,
                addr.to_string(),
            );
            Ok(Some(format!("Connected to {} (FD: {})", addr, fd)))
        }
        Err(e) => Ok(Some(format!("Error connecting: {}", e))),
    }
}

/// Associates a file descriptor with the event port.
pub fn cmd_associate(
    args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    let fd = *args.get_one::<i32>("fd").unwrap();
    let events_str = args.get_one::<String>("events").unwrap();

    let fd_info = match state.get_fd(fd) {
        Some(info) => info,
        None => return Ok(Some(format!("Unknown FD: {}", fd))),
    };

    let events = match crate::port::parse_events(events_str) {
        Ok(e) => e,
        Err(e) => return Ok(Some(format!("Error: {}", e))),
    };

    match crate::port::associate_fd(
        state.port_fd,
        fd_info.raw_fd,
        events,
        fd as usize,
    ) {
        Ok(()) => Ok(Some(format!(
            "Associated FD {} with events {}",
            fd,
            crate::port::format_events(events)
        ))),
        Err(e) => Ok(Some(format!("Error associating: {}", e))),
    }
}

/// Dissociates a file descriptor from the event port.
pub fn cmd_dissociate(
    args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    let fd = *args.get_one::<i32>("fd").unwrap();

    let fd_info = match state.get_fd(fd) {
        Some(info) => info,
        None => return Ok(Some(format!("Unknown FD: {}", fd))),
    };

    match crate::port::dissociate_fd(state.port_fd, fd_info.raw_fd) {
        Ok(()) => Ok(Some(format!("Dissociated FD {}", fd))),
        Err(e) => Ok(Some(format!("Error dissociating: {}", e))),
    }
}

/// Reads from a file descriptor.
pub fn cmd_read(
    args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    let fd = *args.get_one::<i32>("fd").unwrap();
    let nbytes = args.get_one::<usize>("nbytes").copied().unwrap_or(100);

    let fd_info = match state.get_fd(fd) {
        Some(info) => info,
        None => return Ok(Some(format!("Unknown FD: {}", fd))),
    };

    match crate::sockets::read_fd(fd_info.raw_fd, nbytes) {
        Ok(data) => {
            // Check if all bytes are 'X' (the expected data from write).
            let all_x = data.iter().all(|&b| b == b'X');
            if !all_x && !data.is_empty() {
                Ok(Some(format!(
                    "Read {} bytes (warning: not all 'X' as expected)",
                    data.len()
                )))
            } else {
                Ok(Some(format!("Read {} bytes", data.len())))
            }
        }
        Err(e) => {
            // Check if this is EAGAIN/EWOULDBLOCK.
            if e.kind() == std::io::ErrorKind::WouldBlock {
                Ok(Some("No bytes available for reading".to_string()))
            } else {
                Ok(Some(format!("Error reading: {}", e)))
            }
        }
    }
}

/// Writes to a file descriptor.
pub fn cmd_write(
    args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    let fd = *args.get_one::<i32>("fd").unwrap();
    let nbytes = *args.get_one::<usize>("nbytes").unwrap();

    let fd_info = match state.get_fd(fd) {
        Some(info) => info,
        None => return Ok(Some(format!("Unknown FD: {}", fd))),
    };

    match crate::sockets::write_fd(fd_info.raw_fd, nbytes) {
        Ok(written) => Ok(Some(format!("Wrote {} bytes", written))),
        Err(e) => {
            // Check if this is EAGAIN/EWOULDBLOCK.
            if e.kind() == std::io::ErrorKind::WouldBlock {
                Ok(Some("Cannot write without blocking".to_string()))
            } else {
                Ok(Some(format!("Error writing: {}", e)))
            }
        }
    }
}

/// Polls for events on the event port.
pub fn cmd_poll(
    _args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    match crate::port::get_event(state.port_fd) {
        Ok(Some(event)) => {
            let fd = event.user_data as i32;
            let fd_desc = state
                .get_fd(fd)
                .map(|info| info.description.clone())
                .unwrap_or_else(|| format!("unknown FD {}", fd));

            Ok(Some(format!(
                "Event: FD {} ({}), events: {}, object: 0x{:x}",
                fd,
                fd_desc,
                crate::port::format_events(event.events),
                event.object
            )))
        }
        Ok(None) => Ok(Some("No events available".to_string())),
        Err(e) => Ok(Some(format!("Error polling: {}", e))),
    }
}

/// Lists all tracked file descriptors.
pub fn cmd_list(
    _args: ArgMatches,
    state: &mut ReplState,
) -> Result<Option<String>> {
    let fds = state.list_fds();

    if fds.is_empty() {
        return Ok(Some("No tracked file descriptors".to_string()));
    }

    let mut output = String::from("Tracked file descriptors:\n");
    for (fd, info) in fds {
        output.push_str(&format!(
            "  FD {}: {} - {:?}\n",
            fd, info.description, info.fd_type
        ));
    }

    Ok(Some(output))
}
