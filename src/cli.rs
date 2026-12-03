
use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(
    name = "responder-rust",
    version,
    about = "LLMNR/NBT-NS/MDNS poisoner with rogue authentication server in Rust"
)]
pub struct CliArgs {
    /// Interface to listen on (default: all)
    #[arg(long, short = 'I')]
    pub interface: Option<String>,

    /// LLMNR poisoning (UDP 5355)
    #[arg(long, default_value_t = true)]
    pub llmnr: bool,

    /// NBT-NS poisoning (UDP 137)
    #[arg(long, default_value_t = true)]
    pub nbt_ns: bool,

    /// MDNS poisoning (UDP 5353)
    #[arg(long)]
    pub mdns: bool,

    /// SMB rogue server (TCP 445)
    #[arg(long)]
    pub smb: bool,

    /// HTTP rogue server (TCP 80)
    #[arg(long)]
    pub http: bool,

    /// MSSQL rogue server (TCP 1433)
    #[arg(long)]
    pub mssql: bool,

    /// FTP rogue server (TCP 21)
    #[arg(long)]
    pub ftp: bool,

    /// LDAP rogue server (TCP 389)
    #[arg(long)]
    pub ldap: bool,

    /// Bind IP address
    #[arg(long, default_value = "0.0.0.0")]
    pub bind: String,

    /// JSON output
    #[arg(long)]
    pub json: bool,

    /// Output file
    #[arg(long, short = 'o')]
    pub output: Option<String>,

    /// Verbose
    #[arg(long, short = 'v')]
    pub verbose: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cli_parse() {
        let args = CliArgs::parse_from([
            "responder-rust",
            "--llmnr",
            "--smb",
            "-v",
        ]);
        assert!(args.llmnr);
        assert!(args.smb);
        assert!(args.verbose);
    }
}
