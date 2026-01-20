// Event port FFI wrappers for illumos.

use std::io;
use std::os::fd::RawFd;

/// Represents an event retrieved from the port.
#[derive(Debug)]
pub struct PortEvent {
    pub events: i32,
    pub source: u16,
    pub object: usize,
    pub user_data: usize,
}

/// Creates a new event port.
///
/// Returns the file descriptor of the created port.
pub fn create_port() -> io::Result<RawFd> {
    let fd = unsafe { libc::port_create() };
    if fd < 0 { Err(io::Error::last_os_error()) } else { Ok(fd) }
}

/// Associates a file descriptor with the event port.
pub fn associate_fd(
    port_fd: RawFd,
    fd: RawFd,
    events: i32,
    user_data: usize,
) -> io::Result<()> {
    let result = unsafe {
        libc::port_associate(
            port_fd,
            libc::PORT_SOURCE_FD,
            fd as libc::uintptr_t,
            events,
            user_data as *mut libc::c_void,
        )
    };

    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// Dissociates a file descriptor from the event port.
pub fn dissociate_fd(port_fd: RawFd, fd: RawFd) -> io::Result<()> {
    let result = unsafe {
        libc::port_dissociate(
            port_fd,
            libc::PORT_SOURCE_FD,
            fd as libc::uintptr_t,
        )
    };

    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// Retrieves a single event from the port (non-blocking).
///
/// Returns Ok(None) if no events are available.
///
/// Uses port_getn to work around https://www.illumos.org/issues/14912.
pub fn get_event(port_fd: RawFd) -> io::Result<Option<PortEvent>> {
    let mut event: libc::port_event = unsafe { std::mem::zeroed() };
    let mut timeout = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    let mut nget: libc::c_uint = 1;

    let result = unsafe {
        libc::port_getn(port_fd, &mut event, 1, &mut nget, &mut timeout)
    };

    // port_getn can return -1 with errno ETIME but still have events
    // available in nget.
    if nget > 0 {
        Ok(Some(PortEvent {
            events: event.portev_events as i32,
            source: event.portev_source as u16,
            object: event.portev_object as usize,
            user_data: event.portev_user as usize,
        }))
    } else if result < 0 {
        let err = io::Error::last_os_error();
        // ETIME indicates timeout (no events available).
        if err.raw_os_error() == Some(libc::ETIME) {
            Ok(None)
        } else {
            Err(err)
        }
    } else {
        Ok(None)
    }
}

/// Formats event flags as a human-readable string.
pub fn format_events(events: i32) -> String {
    let mut parts = Vec::new();

    if events & libc::POLLIN as i32 != 0 {
        parts.push("POLLIN");
    }
    if events & libc::POLLOUT as i32 != 0 {
        parts.push("POLLOUT");
    }
    if events & libc::POLLERR as i32 != 0 {
        parts.push("POLLERR");
    }
    if events & libc::POLLHUP as i32 != 0 {
        parts.push("POLLHUP");
    }

    if parts.is_empty() { format!("0x{:x}", events) } else { parts.join("|") }
}

/// Parses event flags from a string like "POLLIN", "POLLOUT", or
/// "POLLIN|POLLOUT".
pub fn parse_events(s: &str) -> Result<i32, String> {
    let mut events = 0i32;

    for part in s.split('|') {
        let part = part.trim();
        match part {
            "POLLIN" => events |= libc::POLLIN as i32,
            "POLLOUT" => events |= libc::POLLOUT as i32,
            _ => return Err(format!("Unknown event flag: {}", part)),
        }
    }

    if events == 0 {
        Err("No valid event flags specified".to_string())
    } else {
        Ok(events)
    }
}
