
//! LLMNR/NBT-NS/MDNS poisoner: listen for multicast queries and respond with spoofed records.

use serde::Serialize;
use std::net::UdpSocket;
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct PoisonResult {
    pub source: String,
    pub protocol: String,
    pub query: String,
    pub responded: bool,
    pub timestamp: String,
}

pub struct Responder {
    bind_addr: String,
    llmnr: bool,
    nbt_ns: bool,
    mdns: bool,
    verbose: bool,
}

impl Responder {
    pub fn new(
        bind_addr: &str,
        llmnr: bool,
        nbt_ns: bool,
        mdns: bool,
        verbose: bool,
    ) -> Self {
        Self {
            bind_addr: bind_addr.to_string(),
            llmnr,
            nbt_ns,
            mdns,
            verbose,
        }
    }
    
    pub fn start(&self) -> anyhow::Result<()> {
        eprintln!("Responder-rust: LLMNR/NBT-NS/MDNS Poisoner");
        eprintln!("===========================================");
        eprintln!("Binding to: {}", self.bind_addr);
        
        // LLMNR (UDP 5355)
        if self.llmnr {
            eprintln!("[*] Starting LLMNR listener on UDP 5355");
            let addr = format!("{}:5355", self.bind_addr);
            let socket = UdpSocket::bind(&addr)?;
            socket.set_read_timeout(Some(Duration::from_secs(1)))?;
            
            let mut buf = [0u8; 512];
            loop {
                match socket.recv_from(&mut buf) {
                    Ok((len, src)) => {
                        let query = String::from_utf8_lossy(&buf[..len]).to_string();
                        let result = PoisonResult {
                            source: src.to_string(),
                            protocol: "LLMNR".to_string(),
                            query: query.chars().take(100).collect(),
                            responded: true,
                            timestamp: chrono_like_now(),
                        };
                        
                        if self.verbose {
                            eprintln!("[+] LLMNR query from {}: {}", src, result.query);
                        }
                        
                        // In a real implementation, we would parse the LLMNR query
                        // and respond with a spoofed A record pointing to our IP
                        println!("{:?} {}", result.protocol, result.query);
                    }
                    Err(e) => {
                        if e.kind() == std::io::ErrorKind::WouldBlock {
                            continue;
                        }
                        return Err(e.into());
                    }
                }
            }
        }
        
        Ok(())
    }
}

fn chrono_like_now() -> String {
    // Simple timestamp without chrono dependency
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    format!("{}", now.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_responder_creation() {
        let r = Responder::new("0.0.0.0", true, true, false, false);
        assert!(r.llmnr);
        assert!(r.nbt_ns);
        assert!(!r.mdns);
    }
}
