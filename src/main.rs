
use clap::Parser;
use responder_rust::cli::CliArgs;
use responder_rust::responder::Responder;
use responder_rust::output::{format_json, format_plain};

fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();
    
    let responder = Responder::new(
        &args.bind,
        args.llmnr,
        args.nbt_ns,
        args.mdns,
        args.verbose,
    );
    
    if args.json {
        eprintln!("[!] JSON mode: results will be printed as JSON");
    }
    
    responder.start()?;
    
    Ok(())
}
