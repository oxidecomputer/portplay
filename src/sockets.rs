// Socket management and I/O operations.

use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, RawFd};

/// Creates a TCP server socket bound to the specified address, or an
/// arbitrary port on 127.0.0.1 if no address is provided.
///
/// Returns the listener, its raw FD, and the bound address.
pub fn create_server(
    listen_addr: Option<SocketAddr>,
) -> io::Result<(TcpListener, RawFd, SocketAddr)> {
    // Bind to the specified address, or default to 127.0.0.1:0.
    let bind_addr = listen_addr
        .map(|a| a.to_string())
        .unwrap_or_else(|| "127.0.0.1:0".to_string());
    let listener = TcpListener::bind(&bind_addr)?;
    let addr = listener.local_addr()?;
    let fd = listener.as_raw_fd();

    // Set to non-blocking mode.
    listener.set_nonblocking(true)?;

    Ok((listener, fd, addr))
}

/// Accepts a connection on the server socket.
///
/// Returns None if no connection is available (EAGAIN).
pub fn accept_connection(
    listener: &TcpListener,
) -> io::Result<Option<(TcpStream, RawFd, SocketAddr)>> {
    match listener.accept() {
        Ok((stream, addr)) => {
            // Set to non-blocking mode.
            stream.set_nonblocking(true)?;

            let fd = stream.as_raw_fd();

            Ok(Some((stream, fd, addr)))
        }
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(None),
        Err(e) => Err(e),
    }
}

/// Creates a connection to a remote address.
///
/// Returns the stream and its raw FD.
pub fn create_connection(addr: SocketAddr) -> io::Result<(TcpStream, RawFd)> {
    // Create a blocking connection with timeout.
    let stream =
        TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5))?;

    // Switch to non-blocking mode.
    stream.set_nonblocking(true)?;

    let fd = stream.as_raw_fd();

    Ok((stream, fd))
}

/// Reads from a file descriptor.
///
/// Returns the bytes read.
pub fn read_fd(fd: RawFd, max_bytes: usize) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0u8; max_bytes];

    let result = unsafe {
        libc::read(fd, buffer.as_mut_ptr() as *mut libc::c_void, max_bytes)
    };

    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        buffer.truncate(result as usize);
        Ok(buffer)
    }
}

/// Writes to a file descriptor.
///
/// Returns the number of bytes written.
pub fn write_fd(fd: RawFd, num_bytes: usize) -> io::Result<usize> {
    // Generate dummy data (repeated 'X').
    let data = vec![b'X'; num_bytes];

    let result = unsafe {
        libc::write(fd, data.as_ptr() as *const libc::c_void, num_bytes)
    };

    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(result as usize)
    }
}

/// Parses a socket address from a string like "127.0.0.1:8080".
pub fn parse_socket_addr(s: &str) -> Result<SocketAddr, String> {
    s.parse().map_err(|e| format!("Invalid address: {}", e))
}
