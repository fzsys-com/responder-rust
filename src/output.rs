
//! Output formatting for poisoning results.

use crate::responder::PoisonResult;
use serde::Serialize;

#[derive(Serialize)]
pub struct OutputResult {
    pub source: String,
    pub protocol: String,
    pub query: String,
    pub responded: bool,
    pub timestamp: String,
}

pub fn format_plain(r: &PoisonResult) -> String {
    format!(
        "[{}] {} from {} — {}",
        r.protocol,
        if r.responded { "poisoned" } else { "ignored" },
        r.source,
        r.query
    )
}

pub fn format_json(r: &PoisonResult) -> String {
    let out = OutputResult {
        source: r.source.clone(),
        protocol: r.protocol.clone(),
        query: r.query.clone(),
        responded: r.responded,
        timestamp: r.timestamp.clone(),
    };
    serde_json::to_string(&out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn test_result() -> PoisonResult {
        PoisonResult {
            source: "192.168.1.100:5355".to_string(),
            protocol: "LLMNR".to_string(),
            query: "test.local".to_string(),
            responded: true,
            timestamp: "1234567890".to_string(),
        }
    }
    
    #[test]
    fn test_format_plain() {
        let s = format_plain(&test_result());
        assert!(s.contains("LLMNR"));
        assert!(s.contains("192.168.1.100"));
    }
    
    #[test]
    fn test_format_json() {
        let s = format_json(&test_result());
        assert!(s.contains("\"protocol\""));
        assert!(s.contains("LLMNR"));
    }
}
