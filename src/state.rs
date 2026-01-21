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
    _stream: TcpStream,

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
    _server_fd: RawFd,

    /// The server listener (needs to be kept alive for accept).
    pub server_listener: TcpListener,

    /// The server's listening address (for display purposes).
    _server_addr: SocketAddr,

    /// Map from raw FD to file descriptor info.
    fd_map: HashMap<RawFd, FdInfo>,

    /// System hostname (for prompt display).
    pub hostname: String,

    /// Number of commands executed so far.
    pub command_count: usize,
}

impl ReplState {
    /// Creates a new REPL state with the given port and server.
    pub fn new(
        port_fd: RawFd,
        server_listener: TcpListener,
        server_fd: RawFd,
        server_addr: SocketAddr,
        hostname: String,
    ) -> Self {
        Self {
            port_fd,
            _server_fd: server_fd,
            server_listener,
            _server_addr: server_addr,
            fd_map: HashMap::new(),
            hostname,
            command_count: 0,
        }
    }

    /// Adds a file descriptor to tracking.
    pub fn add_fd(
        &mut self,
        stream: TcpStream,
        raw_fd: RawFd,
        fd_type: FdType,
        description: String,
    ) {
        self.fd_map.insert(
            raw_fd,
            FdInfo { _stream: stream, raw_fd, fd_type, description },
        );
    }

    /// Retrieves information about a tracked file descriptor.
    pub fn get_fd(&self, fd: RawFd) -> Option<&FdInfo> {
        self.fd_map.get(&fd)
    }

    /// Lists all tracked file descriptors.
    pub fn list_fds(&self) -> Vec<(RawFd, &FdInfo)> {
        let mut fds: Vec<_> =
            self.fd_map.iter().map(|(k, v)| (*k, v)).collect();
        fds.sort_by_key(|(fd, _)| *fd);
        fds
    }
}
