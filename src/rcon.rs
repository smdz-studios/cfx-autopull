use std::{net::{SocketAddr, UdpSocket}, time::Duration};

pub fn valid_resource(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128 &&
        value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigError { MissingEndpoint, InvalidEndpoint, MissingPassword, InvalidPassword }

impl ConfigError {
    pub fn label(self) -> &'static str {
        match self {
            Self::MissingEndpoint => "Enter the RCON address",
            Self::InvalidEndpoint => "Invalid RCON address",
            Self::MissingPassword => "Enter the RCON password",
            Self::InvalidPassword => "RCON password cannot contain spaces or control characters",
        }
    }
}

pub fn configuration(endpoint: &str, password: &str) -> Result<SocketAddr, ConfigError> {
    let endpoint = endpoint.trim();
    if endpoint.is_empty() { return Err(ConfigError::MissingEndpoint); }
    let endpoint = if let Some(port) = endpoint.strip_prefix("localhost:") {
        format!("127.0.0.1:{port}")
    } else { endpoint.to_owned() };
    let addr: SocketAddr = endpoint.parse().map_err(|_| ConfigError::InvalidEndpoint)?;
    if addr.port() == 0 || addr.ip().is_unspecified() { return Err(ConfigError::InvalidEndpoint); }
    if password.is_empty() { return Err(ConfigError::MissingPassword); }
    if password.len() > 1024 || password.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(ConfigError::InvalidPassword);
    }
    Ok(addr)
}

pub fn validate(endpoint: &str, password: &str) -> Result<SocketAddr, String> {
    configuration(endpoint, password).map_err(|e| e.label().to_owned())
}

fn send(addr: SocketAddr, password: &str, command: &str) -> Result<(), String> {
    let bind = if addr.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let socket = UdpSocket::bind(bind).map_err(|_| "Could not bind RCON UDP socket")?;
    socket.connect(addr).map_err(|_| "Could not connect RCON socket")?;
    socket.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    socket.set_write_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let mut packet = vec![255; 4];
    packet.extend_from_slice(format!("rcon {password} {command}").as_bytes());
    socket.send(&packet).map_err(|_| "Could not send RCON command")?;
    let mut response = [0u8; 65535];
    let len = socket.recv(&mut response).map_err(|_| "No RCON response; execution is unconfirmed")?;
    if len < 4 || response[..4] != [255; 4] { return Err("Unexpected RCON response".into()); }
    let text = String::from_utf8_lossy(&response[4..len]).to_ascii_lowercase();
    if !text.starts_with("print ") && !text.starts_with("print\n") { return Err("Unexpected RCON response type".into()); }
    if ["bad rcon", "invalid password", "incorrect password"].iter().any(|needle| text.contains(needle)) {
        return Err("RCON authentication rejected".into());
    }
    if text.contains("must set rcon_password") { return Err("RCON disabled on server".into()); }
    if ["no rcon", "rcon_password", "couldn't find", "could not find", "failed", "error", "no such command", "unknown command"].iter().any(|needle| text.contains(needle)) {
        return Err("RCON returned an error; inspect the server console".into());
    }
    Ok(())
}

pub fn probe(endpoint: &str, password: &str) -> Result<(), String> {
    let addr = validate(endpoint, password)?;
    send(addr, password, "sv_maxclients")
}

pub fn deploy(endpoint: &str, password: &str, resource: &str) -> Result<(), String> {
    if !valid_resource(resource) { return Err("Invalid resource name".into()); }
    let addr = validate(endpoint, password)?;
    send(addr, password, "refresh")?;
    send(addr, password, &format!("ensure {resource}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probe_authenticates_without_deploying() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let endpoint = server.local_addr().unwrap().to_string();
        let worker = std::thread::spawn(move || {
            let mut buffer = [0; 1024];
            for response in [b"\xff\xff\xff\xffprint sv_maxclients = 48\n".as_slice(),
                             b"\xff\xff\xff\xffprint Invalid password.\n".as_slice()] {
                let (len, peer) = server.recv_from(&mut buffer).unwrap();
                assert_eq!(&buffer[..4], &[255; 4]);
                assert_eq!(&buffer[4..len], b"rcon example-password sv_maxclients");
                server.send_to(response, peer).unwrap();
            }
        });
        assert!(probe(&endpoint, "example-password").is_ok());
        assert!(probe(&endpoint, "example-password").is_err());
        worker.join().unwrap();
    }

    #[test]
    fn sends_refresh_then_ensure_over_udp() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let endpoint = server.local_addr().unwrap().to_string();
        let worker = std::thread::spawn(move || {
            let mut buffer = [0; 1024];
            for expected in [b"rcon example-password refresh".as_slice(),
                             b"rcon example-password ensure example_resource".as_slice()] {
                let (len, peer) = server.recv_from(&mut buffer).unwrap();
                assert_eq!(&buffer[..4], &[255; 4]);
                assert_eq!(&buffer[4..len], expected);
                server.send_to(b"\xff\xff\xff\xffprint\nOK", peer).unwrap();
            }
        });
        deploy(&endpoint, "example-password", "example_resource").unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn authentication_failure_stops_deployment() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let endpoint = server.local_addr().unwrap().to_string();
        let worker = std::thread::spawn(move || {
            let mut buffer = [0; 1024];
            let (_, peer) = server.recv_from(&mut buffer).unwrap();
            server.send_to(b"\xff\xff\xff\xffprint\nInvalid password", peer).unwrap();
            server.set_read_timeout(Some(Duration::from_millis(250))).unwrap();
            assert!(server.recv_from(&mut buffer).is_err());
        });
        assert!(deploy(&endpoint, "example-password", "example_resource").is_err());
        worker.join().unwrap();
    }

    #[test]
    fn validates_resource_names() {
        assert!(valid_resource("example_resource"));
        for name in ["", "a;quit", "x\nquit", "a b", "../foo"] { assert!(!valid_resource(name)); }
    }
    #[test]
    fn accepts_cfx_password_tokens_and_localhost() {
        for password in ["test:pass?/~", "test;pass,[]{}", "test(abc)", "contraseña-123"] {
            assert!(validate("localhost:30120", password).is_ok());
        }
        assert!(validate(" 127.0.0.1:30120 ", "test").is_ok());
        assert_eq!(configuration("127.0.0.1:30120", ""), Err(ConfigError::MissingPassword));
        assert_eq!(configuration("127.0.0.1:30120", "a\nb"), Err(ConfigError::InvalidPassword));
        assert_eq!(configuration("127.0.0.1:30120", "a\0b"), Err(ConfigError::InvalidPassword));
    }

    #[test]
    fn rejects_invalid_rcon() {
        assert!(validate("127.0.0.1:30120", "secret123").is_ok());
        assert!(validate("127.0.0.1:30120", "a b").is_err());
        assert!(validate("0.0.0.0:30120", "secret123").is_err());
    }
}
