// Application state and file descriptor tracking.

use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::fd::RawFd;

/// Type of a tracked file descriptor.
#[derive(Debug, Clone, Copy)]
pub enum FdType {
    /// A client socket created via `accept`.
    AcceptedConnection,

    /// A client socket created via `connect`.
    OutgoingConnection,
}

/// Information about a tracked file descriptor.
pub struct FdInfo {
    /// The TCP stream (kept alive to maintain FD ownership).
    pub stream: TcpStream,

    /// The actual file descriptor (cached for syscalls).
    pub raw_fd: RawFd,

    /// Type of this FD (accepted vs outgoing).
    pub fd_type: FdType,

    /// Description (e.g., peer address).
    pub description: String,
}

/// Main application state passed to all REPL commands.
pub struct ReplState {
    /// The event port file descriptor.
    pub port_fd: RawFd,

    /// The server socket file descriptor.
    pub server_fd: RawFd,

    /// The server listener (needs to be kept alive for accept).
    pub server_listener: TcpListener,

    /// The server's listening address (for display purposes).
    pub server_addr: SocketAddr,

    /// Map from user-friendly ID (u32) to actual file descriptor info.
    fd_map: HashMap<u32, FdInfo>,

    /// Counter for assigning the next FD identifier.
    next_fd_id: u32,
}

impl ReplState {
    /// Creates a new REPL state with the given port and server.
    pub fn new(
        port_fd: RawFd,
        server_listener: TcpListener,
        server_fd: RawFd,
        server_addr: SocketAddr,
    ) -> Self {
        Self {
            port_fd,
            server_fd,
            server_listener,
            server_addr,
            fd_map: HashMap::new(),
            next_fd_id: 1,
        }
    }

    /// Adds a file descriptor to tracking.
    ///
    /// Returns the assigned ID.
    pub fn add_fd(
        &mut self,
        stream: TcpStream,
        raw_fd: RawFd,
        fd_type: FdType,
        description: String,
    ) -> u32 {
        let id = self.next_fd_id;
        self.next_fd_id += 1;

        self.fd_map.insert(id, FdInfo { stream, raw_fd, fd_type, description });

        id
    }

    /// Retrieves information about a tracked file descriptor.
    pub fn get_fd(&self, id: u32) -> Option<&FdInfo> {
        self.fd_map.get(&id)
    }

    /// Lists all tracked file descriptors.
    pub fn list_fds(&self) -> Vec<(u32, &FdInfo)> {
        let mut fds: Vec<_> =
            self.fd_map.iter().map(|(k, v)| (*k, v)).collect();
        fds.sort_by_key(|(id, _)| *id);
        fds
    }
}
