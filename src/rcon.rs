use std::{net::{SocketAddr, UdpSocket}, time::Duration};

pub fn valid_resource(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128 &&
        value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn validate(endpoint: &str, password: &str) -> Result<SocketAddr, String> {
    let addr: SocketAddr = endpoint.parse().map_err(|_| "Use an IP address and port, e.g. 127.0.0.1:30120")?;
    if addr.port() == 0 || addr.ip().is_unspecified() { return Err("Invalid server endpoint".into()); }
    if password.is_empty() || password.len() > 256 || !password.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.!@#$%^&*+=".contains(&b)) {
        return Err("Enter a non-empty RCON password without spaces or unsupported punctuation".into());
    }
    Ok(addr)
}

fn send(addr: SocketAddr, password: &str, command: &str) -> Result<(), String> {
    let bind = if addr.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let socket = UdpSocket::bind(bind).map_err(|_| "Could not bind RCON UDP socket")?;
    socket.connect(addr).map_err(|_| "Could not connect RCON socket")?;
    socket.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    socket.set_write_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let mut packet = vec![255; 4];
    packet.extend_from_slice(format!("rcon {password} {command}").as_bytes());
    packet.push(0);
    socket.send(&packet).map_err(|_| "Could not send RCON command")?;
    let mut response = [0u8; 65535];
    let len = socket.recv(&mut response).map_err(|_| "No RCON response; execution is unconfirmed")?;
    if len < 4 || response[..4] != [255; 4] { return Err("Unexpected RCON response".into()); }
    let text = String::from_utf8_lossy(&response[4..len]).to_ascii_lowercase();
    if !text.starts_with("print") { return Err("Unexpected RCON response type".into()); }
    if ["bad rcon", "invalid password", "incorrect password", "no rcon", "rcon_password", "couldn't find", "could not find", "failed", "error", "no such command", "unknown command"].iter().any(|needle| text.contains(needle)) {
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
                assert_eq!(&buffer[4..len], b"rcon example-password sv_maxclients\0");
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
            for expected in [b"rcon example-password refresh\0".as_slice(),
                             b"rcon example-password ensure example_resource\0".as_slice()] {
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
    fn rejects_invalid_rcon() {
        assert!(validate("127.0.0.1:30120", "secret123").is_ok());
        assert!(validate("127.0.0.1:30120", "a b").is_err());
        assert!(validate("0.0.0.0:30120", "secret123").is_err());
    }
}
